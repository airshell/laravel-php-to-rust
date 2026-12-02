#!/usr/bin/env bash
set -euo pipefail

LEGACY_APP_DIR="${1:-../legacy-laravel}"
OUTPUT_FILE="${2:-migration-manifest.json}"

if [[ ! -f "${LEGACY_APP_DIR}/artisan" ]]; then
  echo "Error: artisan not found in '${LEGACY_APP_DIR}'." >&2
  echo "Usage: $0 <path-to-legacy-laravel-app> [output-file]" >&2
  exit 1
fi

if ! command -v jq >/dev/null 2>&1; then
  echo "Error: jq is required. Install jq and retry." >&2
  exit 1
fi

echo "Analyzing Laravel PHP application in ${LEGACY_APP_DIR}..."

# 1. Export routes
RAW_ROUTES="$(cd "${LEGACY_APP_DIR}" && php artisan route:list --json)"

# 2. Preserve existing slice/route statuses if manifest already exists (resumable)
EXISTING_STATUS_MAP="{}"
if [[ -f "${OUTPUT_FILE}" ]]; then
  EXISTING_STATUS_MAP="$(jq -c '[.routes[]? | {key: (.method + " " + .uri), value: .status}] | from_entries' "${OUTPUT_FILE}" 2>/dev/null || echo '{}')"
fi

# 3. Inspect Composer dependencies and flag packages needing special Rust mapping
COMPOSER_PACKAGES="[]"
if [[ -f "${LEGACY_APP_DIR}/composer.json" ]]; then
  COMPOSER_PACKAGES="$(jq -c '
    (.require // {}) | to_entries | map(
      select(.key != "php" and .key != "laravel/framework") |
      {
        package: .key,
        constraint: .value,
        rust_mapping_note: (
          if .key == "laravel/sanctum" then "Map to Rust session/cookie or bearer-token auth middleware"
          elif .key == "laravel/passport" then "OAuth2 server; evaluate oauth2 crate or external IdP"
          elif .key == "laravel/horizon" then "Map to Rust Redis queue workers / durable workflows"
          elif .key == "laravel/reverb" then "Map to native Rust Reverb broadcasting"
          elif .key == "laravel/cashier" then "No official Rust port yet; use async-stripe / custom billing"
          elif .key == "laravel/scout" then "Use meilisearch-sdk / typesense / custom search client"
          elif .key == "livewire/livewire" then "Do not 1:1 port; refactor to Inertia (React/Vue/Svelte)"
          elif (.key | startswith("spatie/")) then "Spatie package; check Rust equivalent or implement in Rust"
          else "Review usage in slice audit"
          end
        )
      }
    )
  ' "${LEGACY_APP_DIR}/composer.json")"
fi

# 4. Discover Eloquent models (use `php artisan model:show --json` when available)
MODELS_JSON="[]"
if [[ -d "${LEGACY_APP_DIR}/app/Models" ]]; then
  MODELS_TMP="[]"
  while IFS= read -r model_file; do
    model_name="$(basename "${model_file}" .php)"
    model_info="$(cd "${LEGACY_APP_DIR}" && php artisan model:show "${model_name}" --json 2>/dev/null || true)"
    if [[ -n "${model_info}" ]] && echo "${model_info}" | jq -e . >/dev/null 2>&1; then
      MODELS_TMP="$(jq -c --argjson item "${model_info}" '. + [$item]' <<< "${MODELS_TMP}")"
    else
      MODELS_TMP="$(jq -c --arg name "${model_name}" --arg path "app/Models/${model_name}.php" '. + [{class: $name, path: $path}]' <<< "${MODELS_TMP}")"
    fi
  done < <(find "${LEGACY_APP_DIR}/app/Models" -maxdepth 2 -type f -name '*.php' | sort)
  MODELS_JSON="${MODELS_TMP}"
fi

# 5. List database migrations
MIGRATIONS_JSON="[]"
if [[ -d "${LEGACY_APP_DIR}/database/migrations" ]]; then
  MIGRATIONS_JSON="$(find "${LEGACY_APP_DIR}/database/migrations" -maxdepth 1 -type f -name '*.php' | sort | xargs -I{} basename "{}" | jq -R . | jq -s .)"
fi

# 6. Build dependency-aware, resumable migration manifest
TMP_OUTPUT="${OUTPUT_FILE}.tmp"
echo "${RAW_ROUTES}" | jq \
  --argjson statuses "${EXISTING_STATUS_MAP}" \
  --argjson composer_packages "${COMPOSER_PACKAGES}" \
  --argjson models "${MODELS_JSON}" \
  --argjson migrations "${MIGRATIONS_JSON}" '
  def slice_name:
    (.uri | ltrimstr("/") | split("/") | map(select(. != "api" and . != "v1" and . != "v2")) | .[0] // "root");
  def slice_priority:
    if (.uri | test("login|register|auth|password|sanctum|health|up")) then 1
    elif (.method | test("GET|HEAD")) then 2
    else 3
    end;

  {
    generated_at: (now | todate),
    total_routes: length,
    total_models: ($models | length),
    total_migrations: ($migrations | length),
    composer_packages: $composer_packages,
    models: $models,
    migrations: $migrations,
    routes: (
      map({
        slice: slice_name,
        priority: slice_priority,
        method: .method,
        uri: .uri,
        name: (.name // null),
        action: .action,
        middleware: (.middleware // []),
        status: ($statuses[.method + " " + .uri] // "pending")
      })
      | sort_by(.priority, .slice, .uri)
    )
  }
' > "${TMP_OUTPUT}"

mv "${TMP_OUTPUT}" "${OUTPUT_FILE}"

TOTAL_ROUTES="$(jq '.total_routes' "${OUTPUT_FILE}")"
TOTAL_MODELS="$(jq '.total_models' "${OUTPUT_FILE}")"
TOTAL_MIGRATIONS="$(jq '.total_migrations' "${OUTPUT_FILE}")"
echo "Done: exported ${TOTAL_ROUTES} routes, ${TOTAL_MODELS} models, and ${TOTAL_MIGRATIONS} migrations to ${OUTPUT_FILE}"
