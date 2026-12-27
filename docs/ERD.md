# ERD: Rust API Starter Kit

PostgreSQL. Related: [PRD](./PRD.md) · [Development Phases](./DEVELOPMENT_PHASES.md)

## Diagram

```mermaid
erDiagram
    USERS ||--o{ SESSIONS : has
    USERS ||--o{ PROJECTS : owns
    ROLES ||--o{ USERS : "assigned to"
    ROLES ||--o{ ROLE_PERMISSIONS : grants
    PERMISSIONS ||--o{ ROLE_PERMISSIONS : "granted by"

    ROLES {
        text name PK
    }

    PERMISSIONS {
        text name PK
    }

    ROLE_PERMISSIONS {
        text role PK,FK
        text permission PK,FK
    }

    USERS {
        uuid id PK
        text name
        text email "unique on lower(email)"
        text password_hash
        text role FK
        timestamptz created_at
        timestamptz updated_at
    }

    SESSIONS {
        uuid id PK
        uuid user_id FK
        bytea token_hash UK
        timestamptz expires_at
        timestamptz created_at
    }

    PROJECTS {
        uuid id PK
        uuid user_id FK
        text name
        text description
        text status
        timestamptz created_at
        timestamptz updated_at
    }

    LOGIN_ATTEMPTS {
        bigint id PK
        text email
        timestamptz attempted_at
    }
```

`login_attempts` has no foreign key on purpose: attempts for unknown emails are recorded too.

## Tables

### users
| Column | Type | Constraints |
|---|---|---|
| id | uuid | PK |
| name | text | not null, 1–100 characters |
| email | text | not null, max 254 characters |
| password_hash | text | not null (Argon2id PHC string) |
| role | text | not null, default `'user'`, FK → roles |
| created_at | timestamptz | not null, default `now()` |
| updated_at | timestamptz | not null, default `now()` |

### roles, permissions, role_permissions
| Table | Columns | Constraints |
|---|---|---|
| roles | name text | PK; seeded with `user`, `admin` |
| permissions | name text | PK; `resource.action` |
| role_permissions | role text, permission text | composite PK; FKs, on delete cascade |

Each user has exactly one role. Move to a `user_roles` table only if multiple roles are needed.

### sessions
| Column | Type | Constraints |
|---|---|---|
| id | uuid | PK |
| user_id | uuid | not null, FK → users, on delete cascade |
| token_hash | bytea | not null, unique (SHA-256 of the bearer token) |
| expires_at | timestamptz | not null |
| created_at | timestamptz | not null, default `now()` |

The raw token is returned once at login and held only by the client. Logout deletes the row.

### projects
| Column | Type | Constraints |
|---|---|---|
| id | uuid | PK |
| user_id | uuid | not null, FK → users, on delete cascade |
| name | text | not null, 1–120 characters |
| description | text | not null, default `''`, max 2000 characters |
| status | text | not null, default `'draft'`, one of `draft`, `active`, `archived` |
| created_at | timestamptz | not null, default `now()` |
| updated_at | timestamptz | not null, default `now()` |

### login_attempts
| Column | Type | Constraints |
|---|---|---|
| id | bigint | PK, identity |
| email | text | not null, stored lowercase |
| attempted_at | timestamptz | not null, default `now()` |

Only failed attempts are stored. Rows older than the 15-minute window can be deleted.

## Initial Migration

```sql
CREATE TABLE roles (name text PRIMARY KEY);
CREATE TABLE permissions (name text PRIMARY KEY);
CREATE TABLE role_permissions (
    role       text NOT NULL REFERENCES roles (name) ON DELETE CASCADE,
    permission text NOT NULL REFERENCES permissions (name) ON DELETE CASCADE,
    PRIMARY KEY (role, permission)
);

INSERT INTO roles (name) VALUES ('user'), ('admin');
INSERT INTO permissions (name) VALUES
    ('projects.read'), ('projects.create'), ('projects.update'), ('projects.delete'),
    ('users.read'), ('users.assign_role');
INSERT INTO role_permissions (role, permission)
    SELECT 'admin', name FROM permissions;
INSERT INTO role_permissions (role, permission)
    SELECT 'user', name FROM permissions WHERE name LIKE 'projects.%';

CREATE TABLE users (
    id            uuid PRIMARY KEY,
    name          text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
    email         text NOT NULL CHECK (char_length(email) <= 254),
    password_hash text NOT NULL,
    role          text NOT NULL DEFAULT 'user' REFERENCES roles (name),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX users_email_lower_key ON users (lower(email));

CREATE TABLE sessions (
    id         uuid PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash bytea NOT NULL UNIQUE,
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX sessions_user_id_idx ON sessions (user_id);
CREATE INDEX sessions_expires_at_idx ON sessions (expires_at);

CREATE TABLE projects (
    id          uuid PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name        text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    description text NOT NULL DEFAULT '' CHECK (char_length(description) <= 2000),
    status      text NOT NULL DEFAULT 'draft'
                CHECK (status IN ('draft', 'active', 'archived')),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX projects_user_created_idx ON projects (user_id, created_at DESC, id DESC);
CREATE INDEX projects_user_updated_idx ON projects (user_id, updated_at DESC);

CREATE TABLE login_attempts (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    email        text NOT NULL,
    attempted_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX login_attempts_email_time_idx ON login_attempts (email, attempted_at);
```

## Rules

- IDs are UUIDv7, generated by the application.
- The application sets `updated_at` on every update.
- Every project query filters by `user_id`.
- Changing the role of an admin must lock the admin rows in the same transaction, so two requests cannot remove the last admin.
- First admin: `UPDATE users SET role = 'admin' WHERE lower(email) = lower('you@example.com');`
- Migrations are append-only and are not run on function startup.
- Runtime uses the pooled connection string; migrations use the direct one.
