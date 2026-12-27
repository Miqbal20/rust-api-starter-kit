mod common;

use axum::http::{Method, StatusCode};
use common::{call, register};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn admin(db: &PgPool, email: &str) -> (String, String) {
    let (token, id) = register(db, email).await;
    sqlx::query("UPDATE users SET role = 'admin' WHERE email = $1")
        .bind(email)
        .execute(db)
        .await
        .expect("promote");
    (token, id)
}

async fn set_role(db: &PgPool, token: &str, id: &str, role: &str) -> (StatusCode, Value) {
    let path = format!("/api/v1/users/{id}/role");
    let body = json!({ "role": role });
    call(db, Method::PUT, &path, Some(token), Some(body)).await
}

async fn list(db: &PgPool, token: &str) -> (StatusCode, Value) {
    call(
        db,
        Method::GET,
        "/api/v1/users?per_page=1",
        Some(token),
        None,
    )
    .await
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn a_user_cannot_reach_admin_endpoints(db: PgPool) {
    let (token, id) = register(&db, "ana@example.com").await;

    assert_eq!(list(&db, &token).await.0, StatusCode::FORBIDDEN);
    let (status, body) = set_role(&db, &token, &id, "admin").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "forbidden");

    let role: String = sqlx::query_scalar("SELECT role FROM users")
        .fetch_one(&db)
        .await
        .expect("role");
    assert_eq!(role, "user");
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn role_changes_apply_to_the_existing_token(db: PgPool) {
    let (admin_token, _) = admin(&db, "root@example.com").await;
    let (token, id) = register(&db, "ana@example.com").await;

    let (status, page) = list(&db, &admin_token).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 2);
    assert_eq!(page["data"].as_array().map(Vec::len), Some(1));

    assert_eq!(
        set_role(&db, &admin_token, &id, "admin").await.0,
        StatusCode::OK
    );
    assert_eq!(list(&db, &token).await.0, StatusCode::OK);
    assert_eq!(
        set_role(&db, &admin_token, &id, "user").await.0,
        StatusCode::OK
    );
    assert_eq!(list(&db, &token).await.0, StatusCode::FORBIDDEN);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn the_last_admin_cannot_be_demoted(db: PgPool) {
    let (token, id) = admin(&db, "root@example.com").await;

    let (status, body) = set_role(&db, &token, &id, "user").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "last_admin");
    assert_eq!(list(&db, &token).await.0, StatusCode::OK);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn two_admins_demoting_each_other_leave_one(db: PgPool) {
    let (first, first_id) = admin(&db, "a@example.com").await;
    let (second, second_id) = admin(&db, "b@example.com").await;

    tokio::join!(
        set_role(&db, &first, &second_id, "user"),
        set_role(&db, &second, &first_id, "user"),
    );

    let admins: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE role = 'admin'")
        .fetch_one(&db)
        .await
        .expect("count");
    assert_eq!(admins, 1);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn unknown_user_and_bad_id_are_reported(db: PgPool) {
    let (token, _) = admin(&db, "root@example.com").await;
    let missing = "00000000-0000-0000-0000-000000000000";

    assert_eq!(
        set_role(&db, &token, missing, "admin").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        set_role(&db, &token, "abc", "admin").await.0,
        StatusCode::BAD_REQUEST
    );
}
