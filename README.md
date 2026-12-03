# Laravel PHP to Rust & Go Migration Toolkit

![Laravel PHP to Rust](laravel-php-to-rust.jpg)

AI-assisted **Laravel PHP** ([`laravel/laravel`](https://github.com/laravel/laravel) + [`laravel/framework`](https://github.com/laravel/framework)) to **Laravel for Rust** ([`laravel/rust`](https://github.com/laravel/rust) + [`laravel/rust-framework`](https://github.com/laravel/rust-framework)) and **Laravel for Go** ([`laravel/go`](https://github.com/laravel/go) + [`laravel/go-framework`](https://github.com/laravel/go-framework) / [`go.laravel.com`](https://laravel.com/go)) migration toolkit: Tree-sitter PHP analyzer, version-aware compatibility profiles, vertical-slice agent skills, best-practice guides, and HTTP/DB parity tests.

**Official Target Repositories & Docs:**
- **Laravel for Rust:** [laravel/rust](https://github.com/laravel/rust) · [laravel/rust-framework](https://github.com/laravel/rust-framework) · [Docs](https://laravel.com/rust)
- **Laravel for Go:** [laravel/go](https://github.com/laravel/go) · [laravel/go-framework](https://github.com/laravel/go-framework) · [Docs](https://laravel.com/go)

---

## What This Toolkit Does

Defined in [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) (for Rust) and [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) (for Go), these skills give coding agents a structured, verification-first workflow to migrate Laravel applications without breaking existing schemas, APIs, or frontend clients:

- **Vertical-Slice Porting:** Migrates one complete feature slice at a time (`Database Schema & Model → Validation & Auth → Handler/Service → Route → Frontend Adapter → Feature Test`) instead of risky full-repo rewrites.
- **Architecture Mapping:**
  - **Rust (`laravel/rust-framework`):** Maps PHP Eloquent models, Form Requests, controllers, routes, middleware, policies, queues, broadcasting, and Pest/PHPUnit feature tests to `#[model]`, `#[laravel::input]`, `async` handlers, compile-time `route!` macros, and `#[laravel::test]`.
  - **Go (`go.laravel.com`):** Maps PHP Eloquent models, Form Requests, controllers, routes, middleware, policies, queues, events, and Pest tests to Go structs, `r.Validate[T]` / `r.Query[T]`, resource-oriented handlers, `bootstrap/app.go` registries (`migrations.All`, `jobs.All`, `listeners.All`, `commands.All`), and `laraveltest`.
- **Frontend Integration:**
  - **Inertia.js Monoliths (React, Vue, Svelte):** Preserves `resources/js/pages/**/*` and maps deferred/optional props, shared props, and validation error bags.
  - **Decoupled Frontends (Next.js, Nuxt, SvelteKit, SPAs):** Preserves JSON DTO shapes, HTTP status codes, `422` validation payloads, CORS, and cookie/bearer authentication.
  - **Legacy Blade & Livewire:** Guides porting Blade templates or refactoring Livewire components into Inertia pages.
- **Database & Rollout Safety:** Preserves existing production database schemas, enforces explicit eager loading (no silent lazy loading), and outlines Strangler Fig / parallel rollout rules.

---

## Repository Contents

| Path | Description |
| --- | --- |
| [`skills/`](skills) | 35 MIT-licensed agent skills covering Laravel PHP-to-Rust and PHP-to-Go migration, Laravel for Rust, Laravel for Go, Laravel & PHP, React/Vite/Tailwind, testing, and code quality. |
| [`scripts/export-php-routes.sh`](scripts/export-php-routes.sh) | Analyzes a legacy Laravel PHP app (routes, models, migrations, and `composer.json` dependencies) into a resumable, slice-prioritized `migration-manifest.json`. |
| [`analyzer/`](analyzer) | Rust CLI (`laravel-rust-migrate`) using `tree-sitter-php` to statically analyze PHP projects and generate `migration-manifest.json`, `dependency-graph.json`, `package-compatibility.json`, and `migration-report.md`. |
| [`compatibility/`](compatibility) | Version-aware YAML compatibility profiles (`laravel-php-10/11/12-to-rust-0.x.yaml`) scoring features and Composer packages. |
| [`templates/parity_check.rs`](templates/parity_check.rs) | Integration test template that compares HTTP status codes and JSON/Inertia payloads between the legacy PHP server and the Rust server. |
| [`templates/db_parity_check.rs`](templates/db_parity_check.rs) | Integration test template that verifies database write & row-level parity between isolated PHP and Rust test databases. |
| [`references/ecosystem-mapping.md`](references/ecosystem-mapping.md) | Mapping matrix for common Composer packages, Sanctum/Passport auth, queues, and serialization edge cases (`422` errors, `i64` IDs, decimals). |
| [`examples/posts-crud/README.md`](examples/posts-crud/README.md) | Complete "golden vertical slice" example showing PHP-to-Rust migration for Model, Input Validation, Handler, Route, and Feature Test. |
| [`.github/workflows/migration-verify.yml`](.github/workflows/migration-verify.yml) | GitHub Actions workflow for Rust formatting/linting/tests (`rustfmt`, `clippy`, `cargo test`), frontend typecheck/build, and optional HTTP parity checks. |
| [`laravel-php/`](laravel-php) | Default Laravel PHP codebase included as a structural reference. |
| [`laravel-rust/`](laravel-rust) | Default Laravel for Rust codebase included as a structural reference. |
| [`laravel-go/`](laravel-go) | Default Laravel for Go codebase (`go.laravel.com`) included as a structural reference. |

---

## How to Use

### 1. Install or Load the Skills in Your Agent

Install all 35 skills via `npx` or copy `skills/` into your agent's skills directory (for example, `.agents/skills/` or `.claude/skills/`):

```bash
npx skills add airshell/laravel-php-to-rust-go
```

Or load [`skills/laravel-php-to-rust/SKILL.md`](skills/laravel-php-to-rust/SKILL.md) (for Rust) or [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) (for Go) directly when porting a feature slice.

| Area | Included Skills (`skills/`) |
| --- | --- |
| **Laravel for Rust** | `laravel-php-to-rust` · `laravel-rust-best-practices` · `laravel-rust-testing` · `laravel-rust-audit` · `rust-for-laravel-developers` |
| **Laravel for Go** | `laravel-php-to-go` · `laravel-go-best-practices` · `laravel-go-testing` · `laravel-go-audit` · `go-for-laravel-developers` |
| **Laravel & PHP** | `laravel-best-practices` · `php-best-practices` · `laravel-inertia-react` · `laravel-owasp-security` · `laravel-database-optimization` · `laravel-testing` · `laravel-queues` · `laravel-ai-sdk` · `laravel-mcp` |
| **React & Frontend** | `typescript-react-patterns` · `react-vite-best-practices` · `state-management` · `tailwind-best-practices` · `web-design-guidelines` |
| **Testing & Quality** | `testing-best-practices` · `e2e-playwright-testing` · `test-slop` · `code-slop` · `technical-debt` · `clean-code-principles` |
| **API, SEO & Workflow** | `api-design-patterns` · `seo-best-practices` · `git-workflow` · `project-docs` · `prd-writing` |

> **Tip:** [`laravel-php/`](laravel-php), [`laravel-rust/`](laravel-rust), and [`laravel-go/`](laravel-go) are all included in this repository so you (and your agent) can inspect default project layouts, `composer.json`, `Cargo.toml`, `go.mod`, and conventions side-by-side.

### 2. Analyze Your Legacy PHP Project

Run the static PHP AST analyzer (`laravel-rust-migrate`, requires no PHP runtime or `composer install`) to generate `migration-manifest.json`, `dependency-graph.json`, `package-compatibility.json`, and `migration-report.md`:

```bash
cargo run --manifest-path analyzer/Cargo.toml -- analyze /path/to/legacy-laravel --output-dir .migration
```

Alternatively, if you have `php` and `jq` installed and want live `artisan route:list` / `model:show` output:

```bash
./scripts/export-php-routes.sh /path/to/legacy-laravel migration-manifest.json
```

### 3. Port in Vertical Slices & Verify Parity

Ask your agent to port one route/feature slice at a time. To compare responses between your running PHP and Rust servers:

1. Copy [`templates/parity_check.rs`](templates/parity_check.rs) into your Rust project's `tests/` directory.
2. Start both servers (for example, PHP on `http://127.0.0.1:8000` and Rust on `http://127.0.0.1:3000`) against isolated test databases.
3. Run the ignored parity tests:

```bash
LEGACY_PHP_URL=http://127.0.0.1:8000 \
RUST_APP_URL=http://127.0.0.1:3000 \
cargo test --test parity_check -- --ignored --nocapture
```

### 4. Enable CI Verification

Copy [`.github/workflows/migration-verify.yml`](.github/workflows/migration-verify.yml) into your target repository's `.github/workflows/` directory to automatically run `cargo fmt --check`, `cargo clippy`, `cargo test`, and frontend checks on pushes and pull requests.

### 5. Porting Laravel PHP to Laravel for Go (with Best Practices)

![Laravel PHP to Go](laravel-php-to-go.jpg)

When targeting **Laravel for Go** (`go.laravel.com`, see [`laravel-go/`](laravel-go)), pair the migration skill with the Go best-practices, testing, audit, and language guides:

1. **Load the Go Skill Suite:**
   - [`skills/laravel-php-to-go/SKILL.md`](skills/laravel-php-to-go/SKILL.md) — Core PHP-to-Go porting workflow, registry mapping (`migrations.All`, `jobs.All`, `listeners.All`, `commands.All`), and PHP habit traps.
   - [`skills/laravel-go-best-practices/SKILL.md`](skills/laravel-go-best-practices/SKILL.md) — `go.laravel.com` pitfalls that compile but misbehave (`model.Update` over `model.Save`, passing `db.Transaction`'s `ctx`, eager loading with `With(...)`, `r.Validate` over `r.Bind`, `WhereGroup` for `OrWhere`, `db:",default"` pointers).
   - [`skills/laravel-go-testing/SKILL.md`](skills/laravel-go-testing/SKILL.md) — `laraveltest` fakes, real login/token tests alongside `ActingAs`, and parallel `go test` isolation.
   - [`skills/laravel-go-audit/SKILL.md`](skills/laravel-go-audit/SKILL.md) — 4-step security and correctness audit (`route:list --json`, `go vet`, search patterns, proof tests).
   - [`skills/go-for-laravel-developers/SKILL.md`](skills/go-for-laravel-developers/SKILL.md) — Idiomatic Go 1.27 patterns for PHP/Laravel developers.
2. **Check Installed Framework Docs & Reference App:**
   Compare [`laravel-php/`](laravel-php) against [`laravel-go/`](laravel-go) (`bootstrap/app.go`, `routes/`, `handlers/`, `models/`, `tests/feature/`), and run `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` inside your target Go app to read the exact Markdown docs for the installed `go.laravel.com` version.
3. **Verify Every Ported Slice:**
   ```bash
   gofmt -l .
   go vet ./...
   go test ./...
   npm run types:check && npm run build   # when Inertia frontend is present
   ```

---

## License

This project is licensed under the **MIT License**.

---

## Disclaimer & Legal Notice

- **No Guarantees:** This skill and its accompanying templates/scripts are provided **"as is"**, without warranty or guarantee of any kind (express or implied). `laravel/rust-framework` is under active development, and this skill will continue to evolve and improve as the project progresses. Always review generated code and run thorough tests before deploying to production.
- **Copyright & Trademarks:** All repository content is subject to the repository's copyright terms. **Laravel** and all other framework, product, and company names, logos, and trademarks mentioned in this repository are the property of their respective owners. This project is an independent community resource and is **not** affiliated with, endorsed by, or sponsored by Laravel or any other trademark holders.
