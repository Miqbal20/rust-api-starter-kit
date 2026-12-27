use axum::{Json, extract::State, http::StatusCode};

use super::{
    dto::{AuthResponse, LoginRequest, ProfileResponse, RegisterRequest},
    extractor::CurrentUser,
    repository, service,
};
use crate::{
    error::{AppError, ErrorBody},
    extract::ApiJson,
    state::AppState,
};

/// Create an account and sign in.
#[utoipa::path(
    post, path = "/api/v1/auth/register", tag = "auth",
    request_body = RegisterRequest,
    responses(
        (status = CREATED, body = AuthResponse),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = CONFLICT, body = ErrorBody),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody),
    )
)]
pub async fn register(
    State(state): State<AppState>,
    ApiJson(input): ApiJson<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let response = service::register(&state.db, input).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

/// Sign in with email and password.
#[utoipa::path(
    post, path = "/api/v1/auth/login", tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = OK, body = AuthResponse),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = TOO_MANY_REQUESTS, body = ErrorBody),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    ApiJson(input): ApiJson<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    Ok(Json(service::login(&state.db, input).await?))
}

/// Revoke the token used for this request.
#[utoipa::path(
    post, path = "/api/v1/auth/logout", tag = "auth",
    security(("bearer_token" = [])),
    responses((status = NO_CONTENT), (status = UNAUTHORIZED, body = ErrorBody))
)]
pub async fn logout(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<StatusCode, AppError> {
    repository::delete_session(&state.db, user.session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The signed-in user with their permissions.
#[utoipa::path(
    get, path = "/api/v1/auth/me", tag = "auth",
    security(("bearer_token" = [])),
    responses((status = OK, body = ProfileResponse), (status = UNAUTHORIZED, body = ErrorBody))
)]
pub async fn me(user: CurrentUser) -> Json<ProfileResponse> {
    Json(ProfileResponse {
        id: user.id,
        name: user.name,
        email: user.email,
        role: user.role,
        permissions: user.permissions,
    })
}
