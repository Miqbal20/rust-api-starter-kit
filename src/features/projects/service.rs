use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{
        CreateProjectRequest, ProjectPage, ProjectQuery, ProjectResponse, ProjectStatus,
        UpdateProjectRequest,
    },
    repository::{self, Filter},
};
use crate::{error::AppError, pagination};

pub async fn list(
    db: &PgPool,
    user_id: Uuid,
    query: ProjectQuery,
) -> Result<ProjectPage, AppError> {
    let page = pagination::page(query.page);
    let per_page = pagination::per_page(query.per_page);
    let search = query.search.as_deref().map(str::trim);
    if search.is_some_and(|text| text.contains('\0') || text.chars().count() > 120) {
        return Err(AppError::BadRequest("invalid search text".into()));
    }
    let filter = Filter {
        status: query.status.map(ProjectStatus::as_str),
        search: search.filter(|text| !text.is_empty()),
    };

    let offset = pagination::offset(page, per_page);
    Ok(ProjectPage {
        data: repository::list(db, user_id, &filter, per_page.into(), offset).await?,
        total: repository::count(db, user_id, &filter).await?,
        page,
        per_page,
    })
}

pub async fn create(
    db: &PgPool,
    user_id: Uuid,
    input: CreateProjectRequest,
) -> Result<ProjectResponse, AppError> {
    let input = input.validated()?;
    Ok(repository::insert(
        db,
        Uuid::now_v7(),
        user_id,
        &input.name,
        &input.description,
        input.status.as_str(),
    )
    .await?)
}

/// A project of another user is reported as missing, not as forbidden.
pub async fn get(db: &PgPool, user_id: Uuid, id: Uuid) -> Result<ProjectResponse, AppError> {
    repository::find(db, user_id, id)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn update(
    db: &PgPool,
    user_id: Uuid,
    id: Uuid,
    input: UpdateProjectRequest,
) -> Result<ProjectResponse, AppError> {
    let input = input.validated()?;
    repository::update(
        db,
        user_id,
        id,
        input.name.as_deref(),
        input.description.as_deref(),
        input.status.map(ProjectStatus::as_str),
    )
    .await?
    .ok_or(AppError::NotFound)
}

pub async fn delete(db: &PgPool, user_id: Uuid, id: Uuid) -> Result<(), AppError> {
    if repository::delete(db, user_id, id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}
