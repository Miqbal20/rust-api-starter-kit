use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{PageQuery, Role, UserPage, UserResponse},
    repository,
};
use crate::{error::AppError, pagination};

pub async fn list(db: &PgPool, query: PageQuery) -> Result<UserPage, AppError> {
    let page = pagination::page(query.page);
    let per_page = pagination::per_page(query.per_page);
    let offset = pagination::offset(page, per_page);
    Ok(UserPage {
        data: repository::list(db, per_page.into(), offset).await?,
        total: repository::count(db).await?,
        page,
        per_page,
    })
}

pub async fn assign_role(db: &PgPool, id: Uuid, role: Role) -> Result<UserResponse, AppError> {
    let mut tx = db.begin().await?;

    let admins = repository::lock_admins(&mut tx).await?;
    if role != Role::Admin && admins == [id] {
        return Err(AppError::LastAdmin);
    }
    let user = repository::set_role(&mut tx, id, role.as_str())
        .await?
        .ok_or(AppError::NotFound)?;

    tx.commit().await?;
    Ok(user)
}
