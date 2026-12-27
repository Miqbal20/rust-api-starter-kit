pub mod dto;
pub mod extractor;
mod handler;
mod password;
mod repository;
mod service;
mod token;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handler::register))
        .routes(routes!(handler::login))
        .routes(routes!(handler::logout))
        .routes(routes!(handler::me))
}
