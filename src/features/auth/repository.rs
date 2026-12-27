use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub struct Credentials {
    pub id: Uuid,
    pub password_hash: String,
}

pub struct SessionUser {
    pub session_id: Uuid,
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
    pub permissions: Vec<String>,
}

pub async fn insert_user(
    db: &PgPool,
    id: Uuid,
    name: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO users (id, name, email, password_hash) VALUES ($1, $2, $3, $4)",
        id,
        name,
        email,
        password_hash
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_credentials(
    db: &PgPool,
    email: &str,
) -> Result<Option<Credentials>, sqlx::Error> {
    sqlx::query_as!(
        Credentials,
        "SELECT id, password_hash FROM users WHERE lower(email) = $1",
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn insert_session(
    db: &PgPool,
    id: Uuid,
    user_id: Uuid,
    token_hash: &[u8],
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO sessions (id, user_id, token_hash, expires_at) VALUES ($1, $2, $3, $4)",
        id,
        user_id,
        token_hash,
        expires_at
    )
    .execute(db)
    .await?;
    Ok(())
}

/// The user behind an unexpired session, with the permissions of their current role.
pub async fn find_session_user(
    db: &PgPool,
    token_hash: &[u8],
) -> Result<Option<SessionUser>, sqlx::Error> {
    sqlx::query_as!(
        SessionUser,
        r#"
        SELECT s.id AS session_id, u.id, u.name, u.email, u.role,
               ARRAY(SELECT rp.permission FROM role_permissions rp
                     WHERE rp.role = u.role ORDER BY rp.permission) AS "permissions!"
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = $1 AND s.expires_at > now()
        "#,
        token_hash
    )
    .fetch_optional(db)
    .await
}

pub async fn delete_session(db: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM sessions WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

/// Records the attempt before the password is checked, so parallel requests
/// cannot all slip under the limit.
pub async fn record_attempt(db: &PgPool, email: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        "INSERT INTO login_attempts (email) VALUES ($1) RETURNING id",
        email
    )
    .fetch_one(db)
    .await
}

pub async fn count_recent_attempts(db: &PgPool, email: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM login_attempts
           WHERE email = $1 AND attempted_at > now() - interval '15 minutes'"#,
        email
    )
    .fetch_one(db)
    .await
}

pub async fn delete_attempt(db: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM login_attempts WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn clear_attempts(db: &PgPool, email: &str) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM login_attempts WHERE email = $1", email)
        .execute(db)
        .await?;
    Ok(())
}

/// Removes rows that no longer affect anything. There is no scheduler in a
/// serverless deployment, so this runs after a successful login.
pub async fn delete_stale(db: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(db)
        .await?;
    sqlx::query!("DELETE FROM login_attempts WHERE attempted_at <= now() - interval '15 minutes'")
        .execute(db)
        .await?;
    Ok(())
}
