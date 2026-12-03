# CODEX.md — Using `laravel-php-to-rust` & `laravel-php-to-go` with OpenAI Codex

This file guides **Codex** when using [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) (Rust) or [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) (Go) to port existing Laravel PHP applications.

## Context & References

Before modifying files in a target migration repository, read:

1. **Migration & Best-Practices Skills:**
   - **Rust:** [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) + `laravel-rust-best-practices`
   - **Go:** [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) + `laravel-go-best-practices` / `laravel-go-testing`
2. [`laravel-php/`](laravel-php) — Default Laravel PHP codebase for comparing PHP conventions (`app/`, `routes/`, `database/migrations/`, `tests/`).
3. [`laravel-rust/`](laravel-rust) — Default Laravel for Rust codebase (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`, `resources/js/pages/`, `tests/`, and `laravel-rust/.agents/skills/`).
4. [`laravel-go/`](laravel-go) — Default Laravel for Go codebase (`bootstrap/app.go`, `routes/`, `handlers/`, `models/`, `database/`, `resources/js/pages/`, `tests/`, `go.mod`, and `laravel-go/.agents/skills/`).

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
