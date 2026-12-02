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

echo "Exporting routes from ${LEGACY_APP_DIR}..."

RAW_ROUTES="$(cd "${LEGACY_APP_DIR}" && php artisan route:list --json)"

echo "${RAW_ROUTES}" | jq '{
  generated_at: (now | todate),
  total_routes: length,
  routes: map({
    method: .method,
    uri: .uri,
    name: (.name // null),
    action: .action,
    middleware: (.middleware // []),
    status: "pending"
  })
}' > "${OUTPUT_FILE}"

TOTAL="$(jq '.total_routes' "${OUTPUT_FILE}")"
echo "Done: exported ${TOTAL} routes to ${OUTPUT_FILE}"
