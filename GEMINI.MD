# GEMINI.MD — Using `laravel-php-to-rust` with Gemini / Antigravity

This file guides **Gemini CLI / Antigravity** when using [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) to incorporate changes and migrate existing Laravel PHP projects to Laravel for Rust.

## Installing or Loading the Skill

- **As a Workspace or Global Skill:** Copy [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) to `.agents/skills/laravel-php-to-rust/SKILL.md` (or `~/.gemini/config/skills/laravel-php-to-rust/SKILL.md`).
- **Direct Reference:** Point Gemini to [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) along with both reference directories:
  - [`laravel-php/`](laravel-php) (reference Laravel PHP app)
  - [`laravel-rust/`](laravel-rust) (reference Laravel for Rust app)

## Incorporating Changes in Existing Migrations

1. **Inspect Both Reference Codebases:**
   Compare how the default app is structured in `laravel-php/` (`app/`, `routes/`, `database/`, `tests/`) versus `laravel-rust/` (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`, `tests/`).
2. **Check Target Framework Skills & Docs:**
   Inside your target Laravel for Rust project (modeled after [`laravel-rust/AGENTS.md`](laravel-rust/AGENTS.md)), consult `.agents/skills/` (`writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, `inertia-frontend`) and `Cargo.toml` so generated code matches the installed `laravel-rust` version.
3. **Track & Port by Vertical Slice:**
   - Use [`scripts/export-php-routes.sh`](scripts/export-php-routes.sh) to build `migration-manifest.json` from the legacy PHP app.
   - Port one slice at a time: Schema/Model → Input Validation & Auth → Handler/Service → Route → Frontend → Feature Test.
4. **Verify Parity & Quality:**
   - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
   - Run frontend checks (`npm run types:check`, `npm run build`) if the project has `package.json`.
   - Use [`templates/parity_check.rs`](templates/parity_check.rs) for HTTP/JSON/Inertia parity checks against isolated test databases, and [`.github/workflows/migration-verify.yml`](.github/workflows/migration-verify.yml) for CI.
