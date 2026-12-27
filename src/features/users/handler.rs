use axum::{Json, extract::State};
use uuid::Uuid;

use super::{
    dto::{AssignRoleRequest, PageQuery, UserPage, UserResponse},
    service,
};
use crate::{
    error::{AppError, ErrorBody},
    extract::{ApiJson, ApiPath, ApiQuery},
    features::auth::extractor::{Require, UsersAssignRole, UsersRead},
    state::AppState,
};

/// List all users. Needs `users.read`.
#[utoipa::path(
    get, path = "/api/v1/users", tag = "users",
    params(PageQuery),
    security(("bearer_token" = [])),
    responses(
        (status = OK, body = UserPage),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
    )
)]
pub async fn list(
    State(state): State<AppState>,
    _user: Require<UsersRead>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> Result<Json<UserPage>, AppError> {
    Ok(Json(service::list(&state.db, query).await?))
}

/// Change the role of a user. Needs `users.assign_role`.
#[utoipa::path(
    put, path = "/api/v1/users/{id}/role", tag = "users",
    params(("id" = Uuid, Path)),
    request_body = AssignRoleRequest,
    security(("bearer_token" = [])),
    responses(
        (status = OK, body = UserResponse),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
        (status = NOT_FOUND, body = ErrorBody),
        (status = CONFLICT, body = ErrorBody),
    )
)]
pub async fn assign_role(
    State(state): State<AppState>,
    _user: Require<UsersAssignRole>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(input): ApiJson<AssignRoleRequest>,
) -> Result<Json<UserResponse>, AppError> {
    Ok(Json(service::assign_role(&state.db, id, input.role).await?))
}
