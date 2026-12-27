use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::dto::UserResponse;

pub async fn list(db: &PgPool, limit: i64, offset: i64) -> Result<Vec<UserResponse>, sqlx::Error> {
    sqlx::query_as!(
        UserResponse,
        "SELECT id, name, email, role, created_at FROM users
         ORDER BY created_at DESC, id DESC LIMIT $1 OFFSET $2",
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn count(db: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM users"#)
        .fetch_one(db)
        .await
}

/// Locks every admin row until the transaction ends, so two requests cannot
/// demote the last two admins at the same time.
pub async fn lock_admins(tx: &mut PgConnection) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar!("SELECT id FROM users WHERE role = 'admin' ORDER BY id FOR UPDATE")
        .fetch_all(tx)
        .await
}

pub async fn set_role(
    tx: &mut PgConnection,
    id: Uuid,
    role: &str,
) -> Result<Option<UserResponse>, sqlx::Error> {
    sqlx::query_as!(
        UserResponse,
        "UPDATE users SET role = $2, updated_at = now() WHERE id = $1
         RETURNING id, name, email, role, created_at",
        id,
        role
    )
    .fetch_optional(tx)
    .await
}
