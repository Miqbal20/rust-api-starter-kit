# Development Phases: Rust API Starter Kit

Related: [PRD](./PRD.md) · [ERD](./ERD.md)

Deployment is done by the project owner; development phases are verified locally and in CI.

## Structure

```
rust-api-starter-kit/
├── src/
│   ├── lib.rs              # build_router(state), OpenAPI document
│   ├── main.rs             # Vercel entry point
│   ├── config.rs
│   ├── state.rs
│   ├── error.rs            # one error shape
│   ├── telemetry.rs
│   ├── middleware/         # request id, CORS, security headers, (auth)
│   └── features/
│       ├── health/
│       ├── auth/
│       ├── users/
│       ├── projects/
│       └── dashboard/
├── examples/server.rs      # local server
├── migrations/
├── tests/
├── .sqlx/                  # offline query metadata, committed
├── .cargo/config.toml      # SQLX_OFFLINE=true
├── .github/workflows/ci.yml
└── vercel.json
```

A feature with business logic holds `mod.rs` (routes), `handler.rs`, `service.rs`, `repository.rs`, and `dto.rs`. Dependency direction: handler → service → repository.

## Phase 0: Deploy Spike

- [x] `vercel_runtime` entry point in `src/main.rs` with the Vercel `rust` preset
- [x] `GET /health` through Axum
- [x] Local server binary
- [x] Neon connected through the pooled URL, with no prepared-statement errors
- [ ] Preview deploy (owner)

**Exit criteria:** `/health`, `/health/ready`, and `/docs/` return `200` on the preview.

## Phase 1: Foundation

- [x] Typed config that fails at startup when a variable is missing
- [x] `AppState` with a small, lazily connected pool
- [x] `AppError` with one JSON error shape
- [x] Request ID, structured logs, security headers, CORS
- [x] Initial migration (see [ERD](./ERD.md)) applied, and `.sqlx` generated
- [x] `/health/ready`
- [x] OpenAPI document and Swagger UI
- [x] CI workflow: migrations, `fmt --check`, `clippy -D warnings`, `test`

**Exit criteria:** checks pass; errors return the documented shape; logs carry a request ID.

Verified locally. The CI workflow has not run yet; it runs on the first pull request.

## Phase 2: Authentication and RBAC

- [x] Register, login, logout, me (AU-1 to AU-7)
- [x] Bearer token extractor and OpenAPI security scheme
- [x] Login attempt limit (AU-8)
- [x] Permission extractor (RB-1, RB-2, RB-6)
- [x] Admin user list and role change (RB-3 to RB-5, RB-7)

**Exit criteria:** integration tests cover success and failure for register, login, logout, expired token, rate limit, `403` for a `user` on admin endpoints, and demoting the last admin.

## Phase 3: Projects CRUD

- [x] Repository and service, every query scoped by `user_id`
- [x] Endpoints with validation, permission checks, pagination, and OpenAPI annotations

**Exit criteria:** PR-1 to PR-4 pass, including a test where a second user gets `404` on read, update, and delete.

## Phase 4: Dashboard Summary (MVP)

- [x] `GET /api/v1/dashboard/summary` (DB-1)

**Exit criteria:** register → create project → summary → logout works against a deployed environment.

Each step is covered by integration tests. Not yet verified on a deployment (owner).

## Phase 5: Starter Kit Readiness

- [x] Review the OpenAPI document for completeness
- [x] README: local setup, Vercel deploy, environment variables, adding a module
- [x] Expired session and old login attempt cleanup
- [x] Optional: status filter and name search (PR-5)

**Exit criteria:** a fresh clone reaches a running API in 15 minutes or less using only the README.

Not yet timed on a fresh machine.

## Local Commands

| Command | Purpose |
|---|---|
| `cargo dev` | Start the API on `http://127.0.0.1:3000` |
| `cargo test` | Run tests that need no database |
| `cargo test -- --include-ignored` | Run all tests; set `DATABASE_URL` to a **non-production** direct URL, because each database test creates a temporary database |
| `cargo fmt` / `cargo clippy --all-targets -- -D warnings` | Format and lint |
| `sqlx migrate run` | Apply migrations; set `DATABASE_URL` to the **direct** URL first |
| `cargo sqlx prepare` | Refresh `.sqlx` after changing a query |

## Environment Variables

| Name | Used by | Required | Purpose |
|---|---|---|---|
| `DATABASE_URL` | App | Yes | Pooled Neon connection |
| `DATABASE_URL_DIRECT` | Migrations | Local only | Direct connection |
| `CORS_ALLOWED_ORIGINS` | App | No | Comma-separated frontend origins |
| `RUST_LOG` | App | No | Log level |

## First Admin

Register through the API, then run this against the database:

```sql
UPDATE users SET role = 'admin' WHERE lower(email) = lower('you@example.com');
```

## Definition of Done

- Tests cover positive and negative cases
- `fmt`, `clippy`, and tests pass
- No secrets committed
- Docs updated when behavior changes
