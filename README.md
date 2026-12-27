# Rust API Starter Kit

An API-only starter built with [Axum](https://github.com/tokio-rs/axum), [SQLx](https://github.com/transact-rs/sqlx) and PostgreSQL, deployable to Vercel.

- Bearer token authentication with revocable sessions
- Role-based access control (`user`, `admin`)
- A projects CRUD module and a dashboard summary
- OpenAPI document and Swagger UI
- One error shape, request IDs, structured logs, CORS and security headers

## Requirements

- [Rust](https://rustup.rs) (stable)
- A PostgreSQL database, for example on [Neon](https://neon.com)

## Local Setup

1. Copy the environment file and fill in your connection strings:

   ```bash
   cp .env.example .env
   ```

2. Install the SQLx CLI (compiling it takes a few minutes):

   ```bash
   cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features postgres,rustls
   ```

3. Apply the migrations using the **direct** connection string:

   ```bash
   sqlx migrate run --database-url "<DATABASE_URL_DIRECT>"
   ```

4. Start the API:

   ```bash
   cargo dev
   ```

5. Open <http://127.0.0.1:3000/>. It shows a landing page that links to Swagger UI at `/docs/`.

To call protected endpoints in Swagger UI, register or log in, copy `token` from the response, click **Authorize** and paste it.

### First admin

Registration always creates a `user`. Promote the first admin in your database:

```sql
UPDATE users SET role = 'admin' WHERE lower(email) = lower('you@example.com');
```

After that, admins change roles through `PUT /api/v1/users/{id}/role`.

## Environment Variables

| Name | Required | Purpose |
|---|---|---|
| `DATABASE_URL` | Yes | Connection used by the API. On Neon, use the pooled (`-pooler`) string |
| `DATABASE_URL_DIRECT` | No | Direct connection, kept for running migrations |
| `CORS_ALLOWED_ORIGINS` | No | Comma-separated frontend origins, without paths |
| `RUST_LOG` | No | Log level, default `info` |

## Endpoints

| Method and path | Access |
|---|---|
| `GET /health`, `GET /health/ready` | Public |
| `GET /docs/`, `GET /api/openapi.json` | Public |
| `POST /api/v1/auth/register`, `POST /api/v1/auth/login` | Public |
| `POST /api/v1/auth/logout`, `GET /api/v1/auth/me` | Signed in |
| `GET, POST /api/v1/projects` | Signed in, own projects |
| `GET, PATCH, DELETE /api/v1/projects/{id}` | Signed in, own projects |
| `GET /api/v1/dashboard/summary` | Signed in |
| `GET /api/v1/users`, `PUT /api/v1/users/{id}/role` | Admin |

Errors always look like this:

```json
{
  "error": {
    "code": "validation_failed",
    "message": "some fields are invalid",
    "request_id": "…",
    "fields": [{ "field": "name", "message": "must be 1 to 120 characters" }]
  }
}
```

## Deploy to Vercel

1. Create a separate production database and apply the migrations to it.
2. Import the repository into Vercel.
3. Add `DATABASE_URL` and, if a browser frontend will call the API, `CORS_ALLOWED_ORIGINS`.
4. Deploy, then check `/health`, `/health/ready` and `/docs/`.

Notes:

- `vercel.json` selects the `rust` preset, which deploys `src/main.rs` and sends every request to it. Keep the local server out of that file: a plain server there builds fine, but requests hang with empty logs.
- The [Vercel Rust runtime](https://vercel.com/docs/functions/runtimes/rust) is in Beta.
- `vercel.json` pins the function region to `cle1`. Change it to the region closest to your database.
- Migrations never run on startup.

## Development

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test                        # tests that need no database
cargo test -- --include-ignored   # all tests
```

Database tests need `DATABASE_URL` set to a **non-production** direct connection. Each one creates a temporary database.

SQL queries are checked at compile time against the metadata in `.sqlx/`. After adding or changing a query, run this with `DATABASE_URL` pointing to a migrated database, and commit the result:

```bash
cargo sqlx prepare -- --all-targets
```

## Project Layout

```
src/main.rs         Vercel entry point
examples/server.rs  Local server (`cargo dev`)
src/lib.rs          Router and OpenAPI document
src/features/       One folder per feature
src/middleware/     Request ID, CORS, security headers
migrations/         SQL migrations
tests/              Integration tests
docs/               PRD, ERD and development phases
```

## Adding a Module

Use `src/features/projects/` as the template.

1. Add a migration: `sqlx migrate add <name>`. Include new permissions and grant them to roles there.
2. Create `src/features/<name>/` with `mod.rs` (routes), `handler.rs`, `service.rs`, `repository.rs` and `dto.rs`.
3. Scope every query by the owner's `user_id`.
4. Declare new permissions in `src/features/auth/extractor.rs` and take `Require<...>` in each protected handler.
5. Annotate handlers with `#[utoipa::path]`, including `security` for protected ones.
6. Register the module in `src/features/mod.rs` and merge its routes in `src/lib.rs`.
7. Run `cargo sqlx prepare -- --all-targets` and add tests.

## License

See [LICENSE](./LICENSE).
