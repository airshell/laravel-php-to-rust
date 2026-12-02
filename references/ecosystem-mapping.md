# Laravel PHP → Laravel for Rust: Ecosystem & Edge-Case Mapping

Use this reference alongside [`../skills/laravel-php-to-rust/SKILL.md`](../skills/laravel-php-to-rust/SKILL.md) when auditing `composer.json` dependencies, authentication, queues, and serialization edge cases.

> **Rule of Thumb:** Always verify the exact APIs available in your target project's `Cargo.toml` and `.agents/skills/` before choosing a Rust crate or pattern.

---

## 1. Common Composer Packages → Rust Equivalents

| PHP Package | Rust / `laravel-rust` Strategy | Notes |
| --- | --- | --- |
| `laravel/sanctum` (SPA) | Session/cookie auth + CORS middleware | Configure `Access-Control-Allow-Credentials: true`, explicit allowed origins, and matching `SameSite`/domain cookie settings. |
| `laravel/sanctum` (API tokens) | Bearer-token auth middleware / extractor | Preserve `401` JSON response shape and token scopes/abilities. |
| `laravel/passport` | `oauth2` crate or external IdP (OIDC) | Full OAuth2 server features require explicit architectural review before porting. |
| `laravel/horizon` | Rust Redis queue workers / Durable Workflows | Map delayed/chained jobs to `laravel-rust` queues or durable `async` workflows; preserve retry/backoff semantics. |
| `laravel/reverb` | Native Rust Reverb broadcasting | Preserve channel names, presence/private channel auth endpoints, and event payload JSON keys. |
| `laravel/cashier` | `async-stripe` (or Stripe HTTP client) + webhook handler | Verify Stripe webhook signature verification and idempotency keys carefully. |
| `laravel/scout` | `meilisearch-sdk`, `typesense`, or SQL full-text | Port model `toSearchableArray()` logic into explicit Rust indexing helpers. |
| `livewire/livewire` | **Refactor** to Inertia (React / Vue / Svelte) | Do not attempt 1-to-1 mechanical translation of Livewire PHP state lifecycles. |
| `spatie/laravel-permission` | `#[policy]` structs + role/permission tables | Keep existing `roles`, `permissions`, `model_has_roles` tables if migrating a live DB; enforce checks in input structs/policies. |
| `spatie/laravel-activitylog` | Domain service / listener logging to `activity_log` | Emit audit records explicitly from handlers or event listeners. |
| `spatie/laravel-medialibrary` | `object_store` / S3 client + `media` table | Preserve disk paths, conversions, and signed URL generation. |

---

## 2. Serialization & HTTP Parity Edge Cases

- **422 Validation Payloads:** Decoupled frontends (Next.js, Nuxt, React/Vue SPAs) expect Laravel's standard error envelope:
  ```json
  {
    "message": "The given data was invalid.",
    "errors": {
      "email": ["The email field is required."]
    }
  }
  ```
  Verify that your Rust validation error handler returns this exact structure and `422 Unprocessable Entity` status.
- **64-bit Integer IDs in JavaScript:** JavaScript `Number.MAX_SAFE_INTEGER` is $2^{53} - 1$. If your legacy PHP API serializes snowflake/UUIDs or large `BIGINT` IDs as strings, preserve string serialization in Rust DTOs.
- **Null vs. Omitted Keys:** PHP Eloquent `JsonResource` often includes `null` fields explicitly (`"deleted_at": null`). Avoid `#[serde(skip_serializing_if = "Option::is_none")]` unless the legacy PHP endpoint also omits the key.
- **Decimal & Money Columns:** Never use `f64` for currency or exact decimals. Use `rust_decimal::Decimal` (or integer minor units like cents) matching your PHP/DB precision.
- **Pagination Envelopes:** If clients read `meta.current_page`, `meta.last_page`, `links`, and `data`, replicate that exact JSON wrapper in your Rust `PaginatedDto<T>`.

---

## 3. Runtime, Workflows & Deployment Notes

- **Axum + Tokio Non-Blocking Rule:** `laravel-rust` runs on an async **Axum + Tokio** runtime rather than PHP-FPM's isolated process-per-request model. Never run blocking file/HTTP I/O or heavy CPU work directly inside async handlers; use `async` clients or offload blocking work via `tokio::task::spawn_blocking`.
- **Durable Workflows for Long-Running PHP Chains:** Refactor multi-step, delayed, or webhook-waiting PHP job chains into `laravel-rust` **Durable Workflows**, which can pause across hours or days and resume safely after application restarts or deployments.
- **Compile-Time & CI Tradeoffs:** Cold and `--release` LLVM builds take minutes compared to PHP's instant reload. Iterate locally with `cargo check` and targeted `cargo test <slice>` runs, and keep Cargo caching (such as `Swatinem/rust-cache@v2` in [`.github/workflows/migration-verify.yml`](../.github/workflows/migration-verify.yml)) enabled in CI.
- **Single-Binary Deployment Topology:** Unlike PHP-FPM + Nginx + Supervisor setups, `laravel-rust` compiles to a single lightweight binary (suitable for containers or Laravel Cloud), simplifying web and worker deployment topologies.
