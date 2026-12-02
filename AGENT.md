# Agent Guide: Laravel PHP → Laravel for Rust Migrations

This repository contains the [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) skill, verification templates, and two default reference codebases (`laravel-php/` and `laravel-rust/`) to help AI agents port existing **Laravel PHP** projects into **Laravel for Rust** (`laravel/rust` + `laravel/rust-framework`).

---

## 1. Core Skill & Reference Codebases

Always read and follow [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) before writing migration code.

Use the two included default codebases for side-by-side structural and API comparisons:

- **Legacy PHP Reference ([`laravel-php/`](laravel-php)):** Default `laravel/laravel` layout (`app/`, `routes/`, `database/`, `resources/`, `tests/`, `composer.json`, `artisan`).
- **Target Rust Reference ([`laravel-rust/`](laravel-rust)):** Default `laravel/rust` layout (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/http/middleware/`, `src/models/`, `database/migrations/`, `resources/js/pages/`, `tests/`, `Cargo.toml`, and `laravel-rust/.agents/skills/`).

> **Important:** `laravel/rust-framework` is in active `0.x` development. Never guess Rust APIs from PHP Laravel. Always inspect the target project's `Cargo.toml`, installed crate docs, and `.agents/skills/` (such as `writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, and `inertia-frontend` shown in [`laravel-rust/AGENTS.md`](laravel-rust/AGENTS.md)).

---

## 2. Incorporating Changes into an Existing Laravel Project Migration

When porting features or incorporating changes from an existing Laravel PHP project into a Laravel for Rust project:

1. **Inventory Routes (Optional):**
   Run [`scripts/export-php-routes.sh`](scripts/export-php-routes.sh) against the legacy PHP app to generate a `migration-manifest.json` checklist:
   ```bash
   ./scripts/export-php-routes.sh /path/to/legacy-laravel migration-manifest.json
   ```
2. **Work in Vertical Slices:**
   Port one feature slice at a time:
   `Database Schema & Model → Validation & Auth → Handler/Service → Route → Frontend Adapter → Feature Test`.
   Compare the PHP implementation against `laravel-php/` and map it to the target conventions in `laravel-rust/`:
   - Models, factories, and policies → `src/models/`
   - Request validation & authorization → `#[laravel::input]` / `Valid<T>` / `Query<T>`
   - Controllers → resource-oriented `async` handlers in `src/http/handlers/`
   - Routes → `src/routes/web.rs`, `src/routes/api.rs`, `src/routes/channels.rs`
   - Inertia pages → keep `resources/js/pages/` intact where possible; for decoupled APIs (Next.js/Nuxt/SPAs), preserve JSON DTO keys, HTTP status codes, and `422` error structures.
3. **Preserve Database Parity:**
   Map Rust models to existing production tables (columns, nullability, indexes, foreign keys, enums, timestamps) before adding forward-only migrations. Never rely on silent lazy loading—eager-load all required relations explicitly.
4. **Verify Every Slice:**
   - Rust checks:
     ```bash
     cargo fmt --all -- --check
     cargo clippy --all-targets -- -D warnings
     cargo test
     ```
   - Frontend checks (if `package.json` exists):
     ```bash
     npm run types:check   # or npx tsc --noEmit
     npm run build
     ```
   - HTTP/JSON/Inertia parity checks using [`templates/parity_check.rs`](templates/parity_check.rs) against isolated test databases:
     ```bash
     LEGACY_PHP_URL=http://127.0.0.1:8000 \
     RUST_APP_URL=http://127.0.0.1:3000 \
     cargo test --test parity_check -- --ignored --nocapture
     ```
   - CI automation: copy [`.github/workflows/migration-verify.yml`](.github/workflows/migration-verify.yml) into the target repository.
