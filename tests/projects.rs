mod common;

use axum::http::{Method, StatusCode};
use common::{call, register};
use serde_json::{Value, json};
use sqlx::PgPool;

const PROJECTS: &str = "/api/v1/projects";

async fn create(db: &PgPool, token: &str, body: Value) -> (StatusCode, Value) {
    call(db, Method::POST, PROJECTS, Some(token), Some(body)).await
}

/// Creates a project and returns its path.
async fn project(db: &PgPool, token: &str, name: &str, status: &str) -> String {
    let (code, body) = create(db, token, json!({ "name": name, "status": status })).await;
    assert_eq!(code, StatusCode::CREATED, "{body}");
    format!("{PROJECTS}/{}", body["id"].as_str().expect("id"))
}

async fn get(db: &PgPool, token: &str, path: &str) -> (StatusCode, Value) {
    call(db, Method::GET, path, Some(token), None).await
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn create_read_update_delete(db: PgPool) {
    let (token, _) = register(&db, "ana@example.com").await;
    let path = project(&db, &token, "  First  ", "draft").await;

    let (_, body) = get(&db, &token, &path).await;
    assert_eq!(body["name"], "First");
    assert_eq!(body["description"], "");

    let patch = json!({ "status": "active" });
    let (code, body) = call(&db, Method::PATCH, &path, Some(&token), Some(patch)).await;
    assert_eq!(code, StatusCode::OK, "{body}");
    assert_eq!(
        (&body["name"], &body["status"]),
        (&json!("First"), &json!("active"))
    );

    let (code, _) = call(&db, Method::DELETE, &path, Some(&token), None).await;
    assert_eq!(code, StatusCode::NO_CONTENT);
    assert_eq!(get(&db, &token, &path).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn another_user_gets_not_found(db: PgPool) {
    let (owner, _) = register(&db, "ana@example.com").await;
    let (other, _) = register(&db, "bob@example.com").await;
    let path = project(&db, &owner, "Private", "draft").await;

    assert_eq!(get(&db, &other, &path).await.0, StatusCode::NOT_FOUND);
    let patch = json!({ "name": "Taken" });
    let (code, _) = call(&db, Method::PATCH, &path, Some(&other), Some(patch)).await;
    assert_eq!(code, StatusCode::NOT_FOUND);
    let (code, _) = call(&db, Method::DELETE, &path, Some(&other), None).await;
    assert_eq!(code, StatusCode::NOT_FOUND);

    assert_eq!(get(&db, &other, PROJECTS).await.1["total"], 0);
    assert_eq!(get(&db, &owner, &path).await.1["name"], "Private");
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn invalid_input_writes_nothing(db: PgPool) {
    let (token, _) = register(&db, "ana@example.com").await;

    for body in [json!({ "name": "" }), json!({ "name": "a".repeat(121) })] {
        assert_eq!(
            create(&db, &token, body).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    for body in [
        json!({ "name": "x", "status": "done" }),
        json!({ "name": "x", "user_id": "00000000-0000-0000-0000-000000000000" }),
    ] {
        assert_eq!(create(&db, &token, body).await.0, StatusCode::BAD_REQUEST);
    }
    let huge = json!({ "name": "x", "description": "a".repeat(70_000) });
    assert_eq!(
        create(&db, &token, huge).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(get(&db, &token, PROJECTS).await.1["total"], 0);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn list_is_paginated_filtered_and_searchable(db: PgPool) {
    let (token, _) = register(&db, "ana@example.com").await;
    project(&db, &token, "Alpha", "draft").await;
    project(&db, &token, "Beta 100%", "active").await;
    project(&db, &token, "Gamma", "active").await;

    let (_, page) = get(&db, &token, &format!("{PROJECTS}?per_page=2")).await;
    assert_eq!(page["total"], 3);
    assert_eq!(page["data"][0]["name"], "Gamma");
    assert_eq!(page["data"].as_array().map(Vec::len), Some(2));

    let (_, active) = get(&db, &token, &format!("{PROJECTS}?status=active")).await;
    assert_eq!(active["total"], 2);
    // `%` is plain text, not a wildcard.
    let (_, found) = get(&db, &token, &format!("{PROJECTS}?search=%25")).await;
    assert_eq!(found["total"], 1);
    let (code, _) = get(&db, &token, &format!("{PROJECTS}?status=done")).await;
    assert_eq!(code, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn dashboard_counts_only_your_projects(db: PgPool) {
    let (token, _) = register(&db, "ana@example.com").await;
    let (other, _) = register(&db, "bob@example.com").await;
    project(&db, &other, "Not mine", "active").await;
    let oldest = project(&db, &token, "P0", "draft").await;
    for number in 1..6 {
        project(&db, &token, &format!("P{number}"), "active").await;
    }
    let patch = json!({ "status": "archived" });
    call(&db, Method::PATCH, &oldest, Some(&token), Some(patch)).await;

    let (code, body) = get(&db, &token, "/api/v1/dashboard/summary").await;
    assert_eq!(code, StatusCode::OK, "{body}");
    assert_eq!(body["total_projects"], 6);
    assert_eq!(
        body["by_status"],
        json!({ "draft": 0, "active": 5, "archived": 1 })
    );
    assert_eq!(body["recent_projects"].as_array().map(Vec::len), Some(5));
    assert_eq!(body["recent_projects"][0]["name"], "P0");
}

#[sqlx::test]
#[ignore = "needs a database"]
async fn permissions_are_required(db: PgPool) {
    let (token, _) = register(&db, "ana@example.com").await;
    sqlx::query("DELETE FROM role_permissions WHERE permission = 'projects.create'")
        .execute(&db)
        .await
        .expect("revoke");

    let (code, _) = create(&db, &token, json!({ "name": "x" })).await;
    assert_eq!(code, StatusCode::FORBIDDEN);
    assert_eq!(get(&db, &token, PROJECTS).await.0, StatusCode::OK);
    let (code, _) = call(&db, Method::GET, PROJECTS, None, None).await;
    assert_eq!(code, StatusCode::UNAUTHORIZED);
}
