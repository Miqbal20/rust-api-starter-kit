use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    error::{AppError, ErrorBody},
    features::{
        auth::extractor::{ProjectsRead, Require},
        projects::{dto::ProjectResponse, repository},
    },
    state::AppState,
};

const RECENT_PROJECTS: i64 = 5;

#[derive(Serialize, ToSchema)]
struct StatusSummary {
    draft: i64,
    active: i64,
    archived: i64,
}

#[derive(Serialize, ToSchema)]
struct Summary {
    total_projects: i64,
    by_status: StatusSummary,
    /// The five most recently updated.
    recent_projects: Vec<ProjectResponse>,
}

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(summary))
}

/// Numbers for your dashboard. Needs `projects.read`.
#[utoipa::path(
    get, path = "/api/v1/dashboard/summary", tag = "dashboard",
    security(("bearer_token" = [])),
    responses(
        (status = OK, body = Summary),
        (status = UNAUTHORIZED, body = ErrorBody),
        (status = FORBIDDEN, body = ErrorBody),
    )
)]
async fn summary(
    State(state): State<AppState>,
    Require(user, ..): Require<ProjectsRead>,
) -> Result<Json<Summary>, AppError> {
    let counts = repository::count_by_status(&state.db, user.id).await?;
    let recent_projects = repository::recently_updated(&state.db, user.id, RECENT_PROJECTS).await?;

    Ok(Json(Summary {
        total_projects: counts.draft + counts.active + counts.archived,
        by_status: StatusSummary {
            draft: counts.draft,
            active: counts.active,
            archived: counts.archived,
        },
        recent_projects,
    }))
}
