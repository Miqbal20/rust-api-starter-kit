//! Authentication and permission checks. A handler is protected by what it
//! takes as an argument: `CurrentUser` or `Require<SomePermission>`.

use std::marker::PhantomData;

use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use uuid::Uuid;

use super::{repository, token};
use crate::{error::AppError, state::AppState};

pub struct CurrentUser {
    pub session_id: Uuid,
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
    pub permissions: Vec<String>,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map(|(_, token)| token.trim())
            .ok_or(AppError::Unauthorized)?;

        let user = repository::find_session_user(&state.db, &token::hash(token))
            .await?
            .ok_or(AppError::Unauthorized)?;

        Ok(Self {
            session_id: user.session_id,
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
            permissions: user.permissions,
        })
    }
}

pub trait Permission: Send {
    const NAME: &'static str;
}

/// A signed-in user that holds permission `P`. Anything not granted is denied.
pub struct Require<P: Permission>(pub CurrentUser, pub PhantomData<P>);

impl<P: Permission> FromRequestParts<AppState> for Require<P> {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = CurrentUser::from_request_parts(parts, state).await?;
        if !user.permissions.iter().any(|name| name == P::NAME) {
            return Err(AppError::Forbidden);
        }
        Ok(Self(user, PhantomData))
    }
}

macro_rules! permissions {
    ($($type:ident => $name:literal),* $(,)?) => {
        $(
            pub struct $type;
            impl Permission for $type {
                const NAME: &'static str = $name;
            }
        )*
    };
}

permissions! {
    ProjectsRead => "projects.read",
    ProjectsCreate => "projects.create",
    ProjectsUpdate => "projects.update",
    ProjectsDelete => "projects.delete",
    UsersRead => "users.read",
    UsersAssignRole => "users.assign_role",
}
