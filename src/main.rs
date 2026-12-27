//! Vercel entry point. The Vercel `rust` preset expects this exact path.
//! For a local server use `cargo dev` (`examples/server.rs`).

use rust_api_starter_kit::{build_router, config::Config, state::AppState, telemetry};
use tower::ServiceBuilder;
use vercel_runtime::{Error, axum::VercelLayer};

#[tokio::main]
async fn main() -> Result<(), Error> {
    telemetry::init();
    let config = Config::from_env()?;
    let state = AppState::new(&config)?;
    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(build_router(state));
    vercel_runtime::run(app).await
}
