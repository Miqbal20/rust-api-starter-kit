use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderValue, Method, Request, Response, StatusCode, header},
};
use rust_api_starter_kit::{build_router, config::Config, state::AppState};
use serde_json::Value;
use tower::ServiceExt;

fn app() -> Router {
    let config = Config {
        database_url: "postgresql://user:password@127.0.0.1:1/none".into(),
        cors_allowed_origins: vec![HeaderValue::from_static("https://app.example.com")],
    };
    build_router(AppState::new(&config).expect("valid url"))
}

async fn send(method: Method, path: &str, origin: Option<&str>) -> Response<Body> {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    let request = request.body(Body::empty()).expect("request");
    app().oneshot(request).await.expect("response")
}

async fn get(path: &str) -> Response<Body> {
    send(Method::GET, path, None).await
}

async fn json(response: Response<Body>) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json")
}

#[tokio::test]
async fn health_does_not_need_the_database() {
    assert_eq!(get("/health").await.status(), StatusCode::OK);
}

#[tokio::test]
async fn root_serves_the_landing_page() {
    let response = get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/html; charset=utf-8"
    );
    let body = to_bytes(response.into_body(), 64 * 1024)
        .await
        .expect("body");
    let page = std::str::from_utf8(&body).expect("utf-8");
    assert!(page.contains(r#"href="/docs/""#));
}

#[tokio::test]
async fn readiness_fails_when_the_database_is_unreachable() {
    let response = get("/health/ready").await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json(response).await["error"]["code"], "unavailable");
}

#[tokio::test]
async fn unknown_path_returns_the_error_shape_with_the_request_id() {
    let response = get("/nope").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let header = response.headers()["x-request-id"]
        .to_str()
        .expect("ascii")
        .to_owned();
    let body = json(response).await;
    assert_eq!(body["error"]["code"], "not_found");
    assert_eq!(body["error"]["request_id"], header.as_str());
}

#[tokio::test]
async fn wrong_method_returns_the_error_shape() {
    let response = send(Method::POST, "/health", None).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(json(response).await["error"]["code"], "method_not_allowed");
}

#[tokio::test]
async fn cors_preflight_allows_only_configured_origins() {
    let allowed = |response: &Response<Body>| {
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .cloned()
    };
    let preflight = |origin| send(Method::OPTIONS, "/health", Some(origin));

    let listed = preflight("https://app.example.com").await;
    assert_eq!(
        allowed(&listed),
        Some(HeaderValue::from_static("https://app.example.com"))
    );

    let unlisted = preflight("https://evil.example").await;
    assert_eq!(allowed(&unlisted), None);
}

#[tokio::test]
async fn security_headers_are_set() {
    let response = get("/health").await;
    for name in [
        header::CONTENT_SECURITY_POLICY,
        header::X_CONTENT_TYPE_OPTIONS,
        header::X_FRAME_OPTIONS,
    ] {
        assert!(response.headers().contains_key(&name), "missing {name}");
    }
}

#[tokio::test]
async fn openapi_document_and_swagger_ui_are_served() {
    let spec = json(get("/api/openapi.json").await).await;
    assert!(spec["paths"]["/health/ready"]["get"].is_object());
    assert_eq!(get("/docs/").await.status(), StatusCode::OK);
}

#[tokio::test]
async fn every_protected_endpoint_is_documented_as_protected() {
    let spec = json(get("/api/openapi.json").await).await;
    let public = ["/api/v1/auth/register", "/api/v1/auth/login"];
    let mut operations = 0;
    for (path, item) in spec["paths"].as_object().expect("paths") {
        if !path.starts_with("/api/v1") {
            continue;
        }
        for (method, operation) in item.as_object().expect("path item") {
            operations += 1;
            let protected = operation["security"][0]["bearer_token"].is_array();
            assert_eq!(
                protected,
                !public.contains(&path.as_str()),
                "{method} {path}"
            );
        }
    }
    assert_eq!(operations, 12);
}
