# GEMINI.MD — Using `laravel-php-to-rust` & `laravel-php-to-go` with Gemini / Antigravity

This file guides **Gemini CLI / Antigravity** when using [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) (Rust) or [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) (Go) to incorporate changes and migrate existing Laravel PHP projects.

## Installing or Loading the Skills

- **As Workspace or Global Skills:** Copy the needed skill folders from `skills/` (e.g., `laravel-php-to-rust`, `laravel-rust-best-practices` for Rust; `laravel-php-to-go`, `laravel-go-best-practices`, `laravel-go-testing`, `laravel-go-audit`, `go-for-laravel-developers` for Go) to `.agents/skills/` (or `~/.gemini/config/skills/`).
- **Direct Reference:** Point Gemini to [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) or [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) along with the reference directories:
  - [`laravel-php/`](laravel-php) (reference Laravel PHP app)
  - [`laravel-rust/`](laravel-rust) (reference Laravel for Rust app)
  - [`laravel-go/`](laravel-go) (reference Laravel for Go app)

## Incorporating Changes in Existing Migrations

1. **Inspect Both Reference Codebases:**
   Compare how the default app is structured in `laravel-php/` (`app/`, `routes/`, `database/`, `tests/`) versus `laravel-rust/` (`src/app.rs`, `src/routes/`, `src/http/handlers/`, `src/models/`, `database/migrations/`, `tests/`) or `laravel-go/` (`bootstrap/app.go`, `routes/`, `handlers/`, `models/`, `database/`, `tests/`).
2. **Check Target Framework Skills & Docs:**
   Inside your target project (modeled after [`laravel-rust/AGENTS.md`](laravel-rust/AGENTS.md) or [`laravel-go/AGENTS.md`](laravel-go/AGENTS.md)), consult `.agents/skills/` (`writing-laravel-*-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-*-apps`, `inertia-frontend`) and `Cargo.toml` / `go.mod` so generated code matches the installed framework version.
3. **Track & Port by Vertical Slice:**
   - Use [`scripts/export-php-routes.sh`](scripts/export-php-routes.sh) to build `migration-manifest.json` from the legacy PHP app.
   - Port one slice at a time: Schema/Model → Input Validation & Auth → Handler/Service → Route → Frontend → Feature Test.
4. **Verify Parity & Quality:**
   - **Rust:** Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.
   - **Go:** Run `gofmt -l .`, `go vet ./...`, and `go test ./...`.
   - **Frontend:** Run `npm run types:check` and `npm run build` if the project has `package.json`.
   - Use [`templates/parity_check.rs`](templates/parity_check.rs) for Rust HTTP/JSON/Inertia parity checks against isolated test databases, and [`.github/workflows/migration-verify.yml`](.github/workflows/migration-verify.yml) for CI.
