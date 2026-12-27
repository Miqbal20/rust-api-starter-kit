use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use super::{
    dto::{CreateProjectRequest, ProjectPage, ProjectQuery, ProjectResponse, UpdateProjectRequest},
    service,
};
use crate::{
    error::{AppError, ErrorBody},
    extract::{ApiJson, ApiPath, ApiQuery},
    features::auth::extractor::{
        ProjectsCreate, ProjectsDelete, ProjectsRead, ProjectsUpdate, Require,
    },
    state::AppState,
};

/// List your projects, newest first. Needs `projects.read`.
#[utoipa::path(
    get, path = "/api/v1/projects", tag = "projects",
    params(ProjectQuery),
    security(("bearer_token" = [])),
    responses(
        (status = OK, body = ProjectPage),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
    )
)]
pub async fn list(
    State(state): State<AppState>,
    Require(user, ..): Require<ProjectsRead>,
    ApiQuery(query): ApiQuery<ProjectQuery>,
) -> Result<Json<ProjectPage>, AppError> {
    Ok(Json(service::list(&state.db, user.id, query).await?))
}

/// Create a project. Needs `projects.create`.
#[utoipa::path(
    post, path = "/api/v1/projects", tag = "projects",
    request_body = CreateProjectRequest,
    security(("bearer_token" = [])),
    responses(
        (status = CREATED, body = ProjectResponse),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody),
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Require(user, ..): Require<ProjectsCreate>,
    ApiJson(input): ApiJson<CreateProjectRequest>,
) -> Result<(StatusCode, Json<ProjectResponse>), AppError> {
    let project = service::create(&state.db, user.id, input).await?;
    Ok((StatusCode::CREATED, Json(project)))
}

/// Read one of your projects. Needs `projects.read`.
#[utoipa::path(
    get, path = "/api/v1/projects/{id}", tag = "projects",
    params(("id" = Uuid, Path)),
    security(("bearer_token" = [])),
    responses(
        (status = OK, body = ProjectResponse),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
        (status = NOT_FOUND, body = ErrorBody),
    )
)]
pub async fn get(
    State(state): State<AppState>,
    Require(user, ..): Require<ProjectsRead>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ProjectResponse>, AppError> {
    Ok(Json(service::get(&state.db, user.id, id).await?))
}

/// Change one of your projects. Needs `projects.update`.
#[utoipa::path(
    patch, path = "/api/v1/projects/{id}", tag = "projects",
    params(("id" = Uuid, Path)),
    request_body = UpdateProjectRequest,
    security(("bearer_token" = [])),
    responses(
        (status = OK, body = ProjectResponse),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
        (status = NOT_FOUND, body = ErrorBody),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody),
    )
)]
pub async fn update(
    State(state): State<AppState>,
    Require(user, ..): Require<ProjectsUpdate>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(input): ApiJson<UpdateProjectRequest>,
) -> Result<Json<ProjectResponse>, AppError> {
    Ok(Json(service::update(&state.db, user.id, id, input).await?))
}

/// Delete one of your projects. Needs `projects.delete`.
#[utoipa::path(
    delete, path = "/api/v1/projects/{id}", tag = "projects",
    params(("id" = Uuid, Path)),
    security(("bearer_token" = [])),
    responses(
        (status = NO_CONTENT),
        (status = BAD_REQUEST, body = ErrorBody),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
        (status = NOT_FOUND, body = ErrorBody),
    )
)]
pub async fn delete(
    State(state): State<AppState>,
    Require(user, ..): Require<ProjectsDelete>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service::delete(&state.db, user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
