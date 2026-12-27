mod dto;
mod handler;
mod repository;
mod service;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handler::list))
        .routes(routes!(handler::assign_role))
}
