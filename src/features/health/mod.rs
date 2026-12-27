use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    error::{AppError, ErrorBody},
    state::AppState,
};

#[derive(Serialize, ToSchema)]
struct Health {
    status: &'static str,
}

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(live))
        .routes(routes!(ready))
}

/// The process is running.
#[utoipa::path(get, path = "/health", tag = "health", responses((status = OK, body = Health)))]
async fn live() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// The database is reachable and migrated.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = OK, body = Health),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody),
    )
)]
async fn ready(State(state): State<AppState>) -> Result<Json<Health>, AppError> {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM roles"#)
        .fetch_one(&state.db)
        .await
        .map_err(AppError::Unavailable)?;
    Ok(Json(Health { status: "ok" }))
}
