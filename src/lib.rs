pub mod config;
pub mod error;
pub mod extract;
pub mod features;
pub mod middleware;
pub mod pagination;
pub mod state;
pub mod telemetry;

use axum::{Router, extract::DefaultBodyLimit, response::Html, routing::get};
use state::AppState;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Rust API Starter Kit",
        description = "Every error uses the `ErrorBody` shape. Any endpoint may also answer \
                       `500` (`internal_error`) or `503` (`unavailable`)."
    ),
    modifiers(&BearerAuth)
)]
struct ApiDoc;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi
            .components
            .get_or_insert_with(Default::default)
            .add_security_scheme(
                "bearer_token",
                SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
            );
    }
}

/// All application routes, shared by the Vercel function, the local server and tests.
pub fn build_router(state: AppState) -> Router {
    let (router, openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(features::health::routes())
        .merge(features::auth::routes())
        .merge(features::users::routes())
        .merge(features::projects::routes())
        .merge(features::dashboard::routes())
        .split_for_parts();

    let router = router
        .route("/", get(|| async { Html(include_str!("landing.html")) }))
        .merge(SwaggerUi::new("/docs").url("/api/openapi.json", openapi))
        .fallback(error::not_found)
        .method_not_allowed_fallback(error::method_not_allowed)
        .layer(DefaultBodyLimit::max(64 * 1024));

    middleware::apply(router, &state).with_state(state)
}
