# PRD: Rust API Starter Kit

| | |
|---|---|
| Status | Draft |
| Version | 0.3 |
| Date | 2026-12-27 |
| Owner | Iqbal |
| Related | [ERD](./ERD.md) · [Development Phases](./DEVELOPMENT_PHASES.md) |

## 1. Overview

A reusable **API-only** starter kit written in Rust and deployable to Vercel. It provides authentication, role-based access control (RBAC), one CRUD module (**Projects**), a dashboard summary endpoint, and API documentation (OpenAPI and Swagger UI). The user interface is a separate Nuxt starter kit that consumes this API.

## 2. Problem

Every new Rust API repeats the same setup: routing, configuration, database, migrations, auth, permissions, error handling, and documentation. Deploying to Vercel adds serverless constraints that most Axum tutorials ignore. This kit solves that once.

## 3. Goals and Success Metrics

| Goal | Metric | Target |
|---|---|---|
| Fast setup | Time from clone to a running local API | ≤ 15 minutes |
| Deployable | Production deploy on Vercel from a fresh clone | No code changes, only env vars |
| Easy to extend | Adding a new CRUD module | New folder, one migration, one route registration |
| Frontend ready | A frontend can be built from the OpenAPI document alone | Every `/api/v1` endpoint documented |
| Responsive | p95 server time for warm requests, excluding password hashing | < 300 ms |
| Quality | `fmt`, `clippy -D warnings`, tests in CI | 100% passing on `main` |

## 4. Non-Goals (v1)

- Any user interface (landing page, login page, dashboard screens). Swagger UI is the only HTML served.
- Email verification and password reset (needs an email provider)
- OAuth / social login
- Multi-tenancy, custom roles, and per-user permission overrides
- File uploads, background job queues, WebSockets

## 5. Users

- **Developer:** clones the kit to start a new backend.
- **Frontend application:** the Nuxt starter (or any client) calling the API.
- **End user:** manages their own projects through a client.
- **Admin:** lists users and assigns roles.

## 6. User Stories

- As a user, I want to register, log in, and log out, so that my data stays private.
- As a user, I want to create, view, edit, and delete projects.
- As a user, I want a summary of my projects, so that a dashboard can show it.
- As an admin, I want to assign roles, so that I control who can do what.
- As a frontend developer, I want Swagger UI, so that I can read and try the API.

## 7. Functional Requirements

### Authentication
| ID | Requirement | Priority |
|---|---|---|
| AU-1 | Register with name, email, and password (12–128 characters); returns a token, so the user is signed in | Must |
| AU-2 | Email is unique, case-insensitive | Must |
| AU-3 | Passwords are hashed with Argon2id | Must |
| AU-4 | Login creates a server-side session and returns an opaque token, sent as `Authorization: Bearer <token>` | Must |
| AU-5 | Logout revokes the token immediately | Must |
| AU-6 | Tokens expire after 7 days | Must |
| AU-7 | A wrong email and a wrong password return the same message | Must |
| AU-8 | After 5 failed logins for one email within 15 minutes, further attempts get `429` | Should |

### Access control (RBAC)
| ID | Requirement | Priority |
|---|---|---|
| RB-1 | Two seeded roles: `user` (default at registration) and `admin` | Must |
| RB-2 | Code checks permissions, never role names; anything not granted is denied (`403`) | Must |
| RB-3 | Project permissions cover only the user's own projects, for admins too | Must |
| RB-4 | Admin can list users and change a user's role | Must |
| RB-5 | The last admin cannot be demoted | Must |
| RB-6 | Role changes take effect on the next request | Must |
| RB-7 | The first admin is promoted with a documented SQL statement; registration never accepts a role | Must |

| Permission | `user` | `admin` |
|---|---|---|
| `projects.read`, `projects.create`, `projects.update`, `projects.delete` | yes | yes |
| `users.read`, `users.assign_role` | no | yes |

### Projects
| ID | Requirement | Priority |
|---|---|---|
| PR-1 | Create a project: name (1–120), description (0–2000), status (`draft`, `active`, `archived`) | Must |
| PR-2 | List own projects, paginated (default 20, maximum 100), newest first | Must |
| PR-3 | View, update, and delete own project | Must |
| PR-4 | Another user's project returns `404` | Must |
| PR-5 | Filter by status and search by name | Could |

### Dashboard
| ID | Requirement | Priority |
|---|---|---|
| DB-1 | Summary returns total projects, count per status, and the 5 most recently updated | Must |

### API
| ID | Requirement | Priority |
|---|---|---|
| AP-1 | JSON API under `/api/v1` | Must |
| AP-2 | One error shape with a stable `code`, a `message`, and a `request_id` | Must |
| AP-3 | `GET /health` (no database) and `GET /health/ready` (checks database and migrations) | Must |
| AP-4 | OpenAPI document at `/api/openapi.json`, generated from the code, with auth and error responses | Must |
| AP-5 | Swagger UI at `/docs/` that can call protected endpoints with a bearer token | Must |
| AP-6 | CORS allows only the origins listed in `CORS_ALLOWED_ORIGINS` | Must |

### Endpoints

| Method and path | Access |
|---|---|
| `GET /` (redirects to `/docs/`), `GET /docs/`, `GET /api/openapi.json` | Public |
| `GET /health`, `GET /health/ready` | Public |
| `POST /api/v1/auth/register`, `POST /api/v1/auth/login` | Public |
| `POST /api/v1/auth/logout`, `GET /api/v1/auth/me` | Signed in |
| `GET, POST /api/v1/projects` | `projects.read`, `projects.create` |
| `GET, PATCH, DELETE /api/v1/projects/{id}` | `projects.read`, `projects.update`, `projects.delete` |
| `GET /api/v1/dashboard/summary` | `projects.read` |
| `GET /api/v1/users` | `users.read` |
| `PUT /api/v1/users/{id}/role` | `users.assign_role` |

## 8. Non-Functional Requirements

- **Security:** parameterized queries; input validated at the boundary with unknown fields rejected; strict CORS; security headers; secrets only in environment variables; no passwords or tokens in logs.
- **Serverless:** stateless requests; no in-memory sessions or shared rate limits; small database pool per instance.
- **Observability:** structured logs with a request ID, returned in `x-request-id`.

## 9. Notes for the Nuxt Client

- Set `CORS_ALLOWED_ORIGINS` to the frontend origin.
- Prefer keeping the token in an `HttpOnly` cookie owned by the Nuxt server and forwarding it as a bearer token, rather than in `localStorage`.

## 10. Technical Decisions

| Area | Choice | Reason |
|---|---|---|
| Hosting | Vercel, Rust runtime (`vercel_runtime` 2.4+) | Target platform |
| Framework | Axum 0.8 in one function; `vercel.json` rewrites all paths to it | Same pattern as the official Axum example |
| Database | PostgreSQL on Neon | Managed, has connection pooling |
| Data access | SQLx 0.9 with migrations and offline query metadata | Checked SQL, no ORM |
| Auth | Opaque bearer tokens stored as sessions, not JWT | Works across origins and for non-browser clients; instant revocation |
| API docs | `utoipa` with vendored Swagger UI | Spec generated from code; no download during build |

### References
- [Vercel Axum example](https://github.com/vercel/examples/tree/main/rust/axum)
- [Vercel wait-until example](https://github.com/vercel/examples/tree/main/rust/wait-until)
- [Vercel Rust runtime](https://vercel.com/docs/functions/runtimes/rust)
- [Vercel Function limits](https://vercel.com/docs/functions/limitations)

### Platform constraints
- The Vercel Rust runtime is in **Beta**.
- Request and response bodies are limited to 4.5 MB (streamed responses are exempt).
- The function region is pinned to `cle1`, next to the database in `us-east-2`.

## 11. Assumptions, Risks, Open Questions

| Type | Item | Mitigation |
|---|---|---|
| Risk | Beta runtime may change | Commit `Cargo.lock`; the Vercel adapter is thin and a local server binary exists |
| Assumption | The build works on Vercel with the extra local binary and vendored Swagger UI | Verify at first deploy |
| Risk | Anyone can lock a known email out for 15 minutes by failing five logins | Accepted for v1; add an IP-based limit at the Vercel firewall if abused |
| Risk | Registration reveals that an email is taken (`409`) | Accepted for v1; hiding it needs email verification |
| Risk | Users far from `us-east-2` see high latency | Move database and region closer before real data exists |
| Question | Should the CRUD entity be something other than "Projects"? | Decide before Phase 3 |

## 12. Milestones

See [Development Phases](./DEVELOPMENT_PHASES.md). MVP is complete at the end of Phase 4.
