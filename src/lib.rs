pub mod config;
pub mod error;
pub mod features;
pub mod middleware;
pub mod state;
pub mod telemetry;

use axum::{Router, response::Redirect, routing::get};
use state::AppState;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(info(title = "Rust API Starter Kit"))]
struct ApiDoc;

/// All application routes, shared by the Vercel function, the local server and tests.
pub fn build_router(state: AppState) -> Router {
    let (router, openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(features::health::routes())
        .split_for_parts();

    let router = router
        .route("/", get(|| async { Redirect::temporary("/docs/") }))
        .merge(SwaggerUi::new("/docs").url("/api/openapi.json", openapi))
        .fallback(error::not_found)
        .method_not_allowed_fallback(error::method_not_allowed);

    middleware::apply(router, &state).with_state(state)
}
