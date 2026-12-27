//! Local server, no Vercel needed. Run it with `cargo dev`.

use std::net::SocketAddr;

use rust_api_starter_kit::{build_router, config::Config, state::AppState, telemetry};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    telemetry::init();
    let config = Config::from_env()?;
    let state = AppState::new(&config)?;
    let app = build_router(state);

    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!("listening on http://{address}");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
