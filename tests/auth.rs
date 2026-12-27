mod common;

use axum::http::{Method, StatusCode};
use common::{PASSWORD, call, register};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn login(db: &PgPool, email: &str, password: &str) -> (StatusCode, Value) {
    let body = json!({ "email": email, "password": password });
    call(db, Method::POST, "/api/v1/auth/login", None, Some(body)).await
}

async fn me(db: &PgPool, token: Option<&str>) -> (StatusCode, Value) {
    call(db, Method::GET, "/api/v1/auth/me", token, None).await
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn register_then_login_and_read_the_profile(db: PgPool) {
    register(&db, "Ana@Example.com").await;

    let (status, body) = login(&db, "ana@EXAMPLE.com", PASSWORD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, profile) = me(&db, body["token"].as_str()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(profile["email"], "ana@example.com");
    assert_eq!(profile["role"], "user");
    assert_eq!(profile["permissions"].as_array().map(Vec::len), Some(4));
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn register_rejects_duplicates_bad_input_and_a_role(db: PgPool) {
    register(&db, "ana@example.com").await;
    let send = |body| call(&db, Method::POST, "/api/v1/auth/register", None, Some(body));

    let (status, body) =
        send(json!({ "name": "B", "email": "ANA@example.com", "password": PASSWORD })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "email_taken");

    let (status, body) = send(json!({ "name": "", "email": "nope", "password": "short" })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["fields"].as_array().map(Vec::len), Some(3));

    let (status, _) = send(
        json!({ "name": "B", "email": "b@example.com", "password": PASSWORD, "role": "admin" }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn wrong_password_and_unknown_email_look_the_same(db: PgPool) {
    register(&db, "ana@example.com").await;

    let (wrong_status, wrong) = login(&db, "ana@example.com", "not-the-password").await;
    let (unknown_status, unknown) = login(&db, "who@example.com", "not-the-password").await;
    assert_eq!(wrong_status, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown_status, wrong_status);
    assert_eq!(unknown["error"]["code"], wrong["error"]["code"]);
    assert_eq!(unknown["error"]["message"], wrong["error"]["message"]);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn logout_revokes_only_that_token(db: PgPool) {
    let (first, _) = register(&db, "ana@example.com").await;
    let (_, second) = login(&db, "ana@example.com", PASSWORD).await;

    let (status, _) = call(&db, Method::POST, "/api/v1/auth/logout", Some(&first), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(me(&db, Some(&first)).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(me(&db, second["token"].as_str()).await.0, StatusCode::OK);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn missing_unknown_and_expired_tokens_are_rejected(db: PgPool) {
    let (token, _) = register(&db, "ana@example.com").await;
    assert_eq!(me(&db, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(me(&db, Some("unknown")).await.0, StatusCode::UNAUTHORIZED);

    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 minute'")
        .execute(&db)
        .await
        .expect("expire");
    assert_eq!(me(&db, Some(&token)).await.0, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn sixth_attempt_is_blocked_even_with_the_right_password(db: PgPool) {
    register(&db, "ana@example.com").await;
    for _ in 0..5 {
        let (status, _) = login(&db, "ana@example.com", "not-the-password").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, body) = login(&db, "ana@example.com", PASSWORD).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "too_many_attempts");
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn login_removes_expired_sessions_and_old_attempts(db: PgPool) {
    register(&db, "ana@example.com").await;
    for statement in [
        "UPDATE sessions SET expires_at = now() - interval '1 minute'",
        "INSERT INTO login_attempts (email, attempted_at)
         VALUES ('old@example.com', now() - interval '1 hour')",
    ] {
        sqlx::query(statement).execute(&db).await.expect("prepare");
    }

    assert_eq!(
        login(&db, "ana@example.com", PASSWORD).await.0,
        StatusCode::OK
    );

    let left: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM sessions), (SELECT count(*) FROM login_attempts)",
    )
    .fetch_one(&db)
    .await
    .expect("count");
    assert_eq!(left, (1, 0));
}
