# CLAUDE.md — Using `laravel-php-to-rust` with Claude Code

This file guides **Claude Code** when using [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) to port an existing Laravel PHP application into Laravel for Rust.

## Skill & Reference Setup

1. **Read the Migration Skill First:**
   Load [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) before proposing or writing any migration code.
2. **Consult the Bundled Reference Codebases:**
   - [`laravel-php/`](laravel-php) — Default Laravel PHP structure (`app/`, `routes/`, `database/`, `resources/`, `tests/`, `composer.json`).
   - [`laravel-rust/`](laravel-rust) — Default Laravel for Rust structure (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`, `resources/js/pages/`, `tests/`, `Cargo.toml`, and `laravel-rust/.agents/skills/`).
3. **Always Verify Installed Rust APIs:**
   In the target Rust repository, read `Cargo.toml`, `AGENTS.md`, and `.agents/skills/` before generating code. Installed `laravel-rust` crate docs override assumptions from PHP Laravel.

## Workflow for Existing Project Migrations

- **Step 1 — Export Route Manifest:** If migrating an existing PHP app, run:
  ```bash
  ./scripts/export-php-routes.sh /path/to/legacy-laravel migration-manifest.json
  ```
- **Step 2 — Port One Vertical Slice at a Time:**
  Audit the PHP slice (model, migration, form request, controller, policy, routes, frontend view/API, tests), then implement the Rust slice (`src/models/` → `#[laravel::input]` → `src/http/handlers/` → `src/routes/` → frontend → `tests/`).
- **Step 3 — Maintain API & Schema Parity:**
  - Match existing DB columns, types, nullability, and relationships; eager-load explicitly.
  - Keep Inertia `resources/js/pages/` intact or preserve exact JSON DTO shapes and `422` validation payloads for decoupled frontends.
- **Step 4 — Run Verification Before Reporting Done:**
  - `cargo fmt --all -- --check`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo test`
  - Frontend typecheck/build (`npm run types:check` / `npm run build`) when applicable
  - Optional HTTP parity test from [`templates/parity_check.rs`](templates/parity_check.rs) against isolated test databases.

## Rules for Claude Code

- Do **not** rewrite the entire application in one pass; land and verify one vertical slice at a time.
- Do **not** skip, weaken, or delete ported tests to make `cargo test` pass.
- Do **not** duplicate destructive write operations against a shared production database during parallel PHP/Rust testing.
