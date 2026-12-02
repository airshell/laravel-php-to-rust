# CODEX.md — Using `laravel-php-to-rust` with OpenAI Codex

This file guides **Codex** when using [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) to port existing Laravel PHP applications and incorporate migration changes into Laravel for Rust.

## Context & References

Before modifying files in a target migration repository, read:

1. [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) — Core migration rules, architecture mapping table, frontend patterns, and Strangler Fig rollout rules.
2. [`laravel-php/`](laravel-php) — Default Laravel PHP codebase for comparing PHP conventions (`app/`, `routes/`, `database/migrations/`, `tests/`).
3. [`laravel-rust/`](laravel-rust) — Default Laravel for Rust codebase for comparing Rust conventions (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`, `resources/js/pages/`, `tests/`, and `laravel-rust/.agents/skills/`).

## Execution Checklist for Existing Project Migrations

1. **Discover Routes:**
   ```bash
   ./scripts/export-php-routes.sh /path/to/legacy-laravel migration-manifest.json
   ```
2. **Implement One Vertical Slice:**
   - Map PHP Eloquent models (`app/Models/`) to `src/models/` with explicit types and eager loading.
   - Map Form Requests (`app/Http/Requests/`) to `#[laravel::input]` / `Valid<T>` structs with explicit authorization.
   - Map Controllers (`app/Http/Controllers/`) to lean, resource-oriented `async` handlers in `src/http/handlers/`.
   - Map `routes/web.php` and `routes/api.php` to `src/routes/web.rs` and `src/routes/api.rs`.
   - Keep Inertia React/Vue/Svelte pages intact or preserve exact JSON DTOs and `422` validation payloads for decoupled frontends.
   - Port Pest/PHPUnit feature tests to `#[laravel::test]` in `tests/`.
3. **Validate Before Finishing:**
   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
   When both PHP and Rust servers are running on isolated test databases, verify HTTP/JSON/Inertia parity with [`templates/parity_check.rs`](templates/parity_check.rs):
   ```bash
   LEGACY_PHP_URL=http://127.0.0.1:8000 \
   RUST_APP_URL=http://127.0.0.1:3000 \
   cargo test --test parity_check -- --ignored --nocapture
   ```
4. **CI Integration:**
   Include [`.github/workflows/migration-verify.yml`](.github/workflows/migration-verify.yml) in the target repository to enforce formatting, Clippy, tests, frontend builds, and optional parity checks.
