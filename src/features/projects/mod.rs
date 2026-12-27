pub mod dto;
mod handler;
pub mod repository;
mod service;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handler::list, handler::create))
        .routes(routes!(handler::get, handler::update, handler::delete))
}
