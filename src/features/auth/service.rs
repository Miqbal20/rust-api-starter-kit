use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{AuthResponse, LoginRequest, ProfileResponse, RegisterRequest},
    password, repository, token,
};
use crate::error::AppError;

const SESSION_DAYS: i64 = 7;
const MAX_FAILED_ATTEMPTS: i64 = 5;

pub async fn register(db: &PgPool, input: RegisterRequest) -> Result<AuthResponse, AppError> {
    let input = input.validated()?;
    let password_hash = password::hash(input.password).await?;

    repository::insert_user(
        db,
        Uuid::now_v7(),
        &input.name,
        &input.email,
        &password_hash,
    )
    .await
    .map_err(|error| match error {
        sqlx::Error::Database(ref cause) if cause.is_unique_violation() => AppError::EmailTaken,
        other => other.into(),
    })?;

    let user = repository::find_credentials(db, &input.email)
        .await?
        .ok_or_else(|| AppError::Internal("registered user is missing".into()))?;
    open_session(db, user.id).await
}

pub async fn login(db: &PgPool, input: LoginRequest) -> Result<AuthResponse, AppError> {
    let input = input.validated()?;

    let attempt = repository::record_attempt(db, &input.email).await?;
    if repository::count_recent_attempts(db, &input.email).await? > MAX_FAILED_ATTEMPTS {
        // A blocked request must not extend the lockout.
        repository::delete_attempt(db, attempt).await?;
        return Err(AppError::TooManyAttempts);
    }

    let user = repository::find_credentials(db, &input.email).await?;
    let stored = user.as_ref().map(|user| user.password_hash.clone());
    let valid = password::verify(input.password, stored).await?;
    let Some(user) = user.filter(|_| valid) else {
        return Err(AppError::InvalidCredentials);
    };

    repository::clear_attempts(db, &input.email).await?;
    // Housekeeping must never fail a valid login.
    if let Err(error) = repository::delete_stale(db).await {
        tracing::warn!(%error, "cleanup of stale rows failed");
    }
    open_session(db, user.id).await
}

async fn open_session(db: &PgPool, user_id: Uuid) -> Result<AuthResponse, AppError> {
    let token = token::generate()?;
    let token_hash = token::hash(&token);
    let expires_at = Utc::now() + Duration::days(SESSION_DAYS);
    repository::insert_session(db, Uuid::now_v7(), user_id, &token_hash, expires_at).await?;

    let user = repository::find_session_user(db, &token_hash)
        .await?
        .ok_or_else(|| AppError::Internal("new session is missing".into()))?;

    Ok(AuthResponse {
        token,
        expires_at,
        user: ProfileResponse {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
            permissions: user.permissions,
        },
    })
}
