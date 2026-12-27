use axum::{extract::Request, middleware::Next, response::Response};
use tracing::Span;

tokio::task_local! {
    static REQUEST_ID: String;
}

fn from_request<B>(request: &axum::http::Request<B>) -> &str {
    request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

/// Makes the request ID available to error responses.
pub async fn scope(request: Request, next: Next) -> Response {
    let id = from_request(&request).to_owned();
    REQUEST_ID.scope(id, next.run(request)).await
}

/// The ID of the request being handled, or an empty string outside a request.
pub fn current() -> String {
    REQUEST_ID.try_with(Clone::clone).unwrap_or_default()
}

/// The query string is left out because it may carry sensitive values.
pub fn make_span<B>(request: &axum::http::Request<B>) -> Span {
    tracing::info_span!(
        "request",
        request_id = from_request(request),
        method = %request.method(),
        path = request.uri().path(),
    )
}
