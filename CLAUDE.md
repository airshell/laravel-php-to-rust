# CLAUDE.md — Using `laravel-php-to-rust` & `laravel-php-to-go` with Claude Code

This file guides **Claude Code** when using [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) (Rust) or [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) (Go) to port an existing Laravel PHP application.

## Skill & Reference Setup

1. **Read the Migration & Best-Practices Skills First:**
   - **Rust:** Load [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) and `laravel-rust-best-practices` before writing Rust migration code.
   - **Go:** Load [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) and `laravel-go-best-practices` (plus `laravel-go-testing` / `laravel-go-audit`) before writing Go migration code.
2. **Consult the Bundled Reference Codebases:**
   - [`laravel-php/`](laravel-php) — Default Laravel PHP structure (`app/`, `routes/`, `database/`, `resources/`, `tests/`, `composer.json`).
   - [`laravel-rust/`](laravel-rust) — Default Laravel for Rust structure (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`, `resources/js/pages/`, `tests/`, `Cargo.toml`, and `laravel-rust/.agents/skills/`).
   - [`laravel-go/`](laravel-go) — Default Laravel for Go structure (`bootstrap/app.go`, `routes/`, `handlers/`, `models/`, `database/`, `resources/js/pages/`, `tests/`, `go.mod`, and `laravel-go/.agents/skills/`).
3. **Always Verify Installed Target APIs:**
   In the target repository, read `Cargo.toml` (Rust) or `go.mod` + `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` (Go), `AGENTS.md`, and `.agents/skills/` before generating code. Installed framework docs override assumptions from PHP Laravel.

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
