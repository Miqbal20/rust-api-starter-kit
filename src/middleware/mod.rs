pub mod cors;
pub mod request_id;
pub mod security_headers;

use axum::{Router, middleware::from_fn};
use tower::ServiceBuilder;
use tower_http::{
    catch_panic::CatchPanicLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::{error, state::AppState};

/// Layers run top to bottom on the way in.
pub fn apply(router: Router<AppState>, state: &AppState) -> Router<AppState> {
    let trace = TraceLayer::new_for_http()
        .make_span_with(request_id::make_span)
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    security_headers::apply(router).layer(
        ServiceBuilder::new()
            .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
            .layer(PropagateRequestIdLayer::x_request_id())
            .layer(trace)
            .layer(cors::layer(&state.cors_allowed_origins))
            .layer(from_fn(request_id::scope))
            .layer(CatchPanicLayer::custom(error::from_panic)),
    )
}
