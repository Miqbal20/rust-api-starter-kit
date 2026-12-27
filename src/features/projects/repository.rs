//! Every query is scoped by `user_id`, so one user can never reach another's rows.

use sqlx::PgPool;
use uuid::Uuid;

use super::dto::ProjectResponse;

pub struct Filter<'a> {
    pub status: Option<&'a str>,
    pub search: Option<&'a str>,
}

pub async fn list(
    db: &PgPool,
    user_id: Uuid,
    filter: &Filter<'_>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ProjectResponse>, sqlx::Error> {
    sqlx::query_as!(
        ProjectResponse,
        r#"SELECT id, name, description, status, created_at, updated_at FROM projects
           WHERE user_id = $1
             AND ($2::text IS NULL OR status = $2)
             AND ($3::text IS NULL OR strpos(lower(name), lower($3)) > 0)
           ORDER BY created_at DESC, id DESC
           LIMIT $4 OFFSET $5"#,
        user_id,
        filter.status,
        filter.search,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn count(db: &PgPool, user_id: Uuid, filter: &Filter<'_>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM projects
           WHERE user_id = $1
             AND ($2::text IS NULL OR status = $2)
             AND ($3::text IS NULL OR strpos(lower(name), lower($3)) > 0)"#,
        user_id,
        filter.status,
        filter.search
    )
    .fetch_one(db)
    .await
}

pub async fn insert(
    db: &PgPool,
    id: Uuid,
    user_id: Uuid,
    name: &str,
    description: &str,
    status: &str,
) -> Result<ProjectResponse, sqlx::Error> {
    sqlx::query_as!(
        ProjectResponse,
        "INSERT INTO projects (id, user_id, name, description, status)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, name, description, status, created_at, updated_at",
        id,
        user_id,
        name,
        description,
        status
    )
    .fetch_one(db)
    .await
}

pub async fn find(
    db: &PgPool,
    user_id: Uuid,
    id: Uuid,
) -> Result<Option<ProjectResponse>, sqlx::Error> {
    sqlx::query_as!(
        ProjectResponse,
        "SELECT id, name, description, status, created_at, updated_at FROM projects
         WHERE id = $1 AND user_id = $2",
        id,
        user_id
    )
    .fetch_optional(db)
    .await
}

pub async fn update(
    db: &PgPool,
    user_id: Uuid,
    id: Uuid,
    name: Option<&str>,
    description: Option<&str>,
    status: Option<&str>,
) -> Result<Option<ProjectResponse>, sqlx::Error> {
    sqlx::query_as!(
        ProjectResponse,
        "UPDATE projects SET
             name = COALESCE($3, name),
             description = COALESCE($4, description),
             status = COALESCE($5, status),
             updated_at = now()
         WHERE id = $1 AND user_id = $2
         RETURNING id, name, description, status, created_at, updated_at",
        id,
        user_id,
        name,
        description,
        status
    )
    .fetch_optional(db)
    .await
}

/// Returns whether a row was deleted.
pub async fn delete(db: &PgPool, user_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM projects WHERE id = $1 AND user_id = $2",
        id,
        user_id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub struct StatusCounts {
    pub draft: i64,
    pub active: i64,
    pub archived: i64,
}

pub async fn count_by_status(db: &PgPool, user_id: Uuid) -> Result<StatusCounts, sqlx::Error> {
    sqlx::query_as!(
        StatusCounts,
        r#"SELECT
               count(*) FILTER (WHERE status = 'draft') AS "draft!",
               count(*) FILTER (WHERE status = 'active') AS "active!",
               count(*) FILTER (WHERE status = 'archived') AS "archived!"
           FROM projects WHERE user_id = $1"#,
        user_id
    )
    .fetch_one(db)
    .await
}

pub async fn recently_updated(
    db: &PgPool,
    user_id: Uuid,
    limit: i64,
) -> Result<Vec<ProjectResponse>, sqlx::Error> {
    sqlx::query_as!(
        ProjectResponse,
        "SELECT id, name, description, status, created_at, updated_at FROM projects
         WHERE user_id = $1 ORDER BY updated_at DESC, id DESC LIMIT $2",
        user_id,
        limit
    )
    .fetch_all(db)
    .await
}
