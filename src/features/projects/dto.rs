use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::error::{AppError, FieldError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    #[default]
    Draft,
    Active,
    Archived,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ProjectResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    /// `draft`, `active` or `archived`.
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct ProjectPage {
    pub data: Vec<ProjectResponse>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ProjectQuery {
    /// Starts at 1.
    pub page: Option<u32>,
    /// Default 20, maximum 100.
    pub per_page: Option<u32>,
    pub status: Option<ProjectStatus>,
    /// Case-insensitive search in the name.
    pub search: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateProjectRequest {
    #[schema(min_length = 1, max_length = 120)]
    pub name: String,
    #[serde(default)]
    #[schema(max_length = 2000)]
    pub description: String,
    #[serde(default)]
    pub status: ProjectStatus,
}

/// Only the fields that are sent are changed.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateProjectRequest {
    #[schema(min_length = 1, max_length = 120)]
    pub name: Option<String>,
    #[schema(max_length = 2000)]
    pub description: Option<String>,
    pub status: Option<ProjectStatus>,
}

/// PostgreSQL text cannot hold a NUL character.
fn name_error(name: &str) -> Option<FieldError> {
    let valid = (1..=120).contains(&name.chars().count()) && !name.contains('\0');
    (!valid).then_some(FieldError {
        field: "name",
        message: "must be 1 to 120 characters",
    })
}

fn description_error(description: &str) -> Option<FieldError> {
    let valid = description.chars().count() <= 2000 && !description.contains('\0');
    (!valid).then_some(FieldError {
        field: "description",
        message: "must be at most 2000 characters",
    })
}

fn check(errors: impl IntoIterator<Item = Option<FieldError>>) -> Result<(), AppError> {
    let errors: Vec<_> = errors.into_iter().flatten().collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(AppError::Validation(errors))
    }
}

impl CreateProjectRequest {
    pub fn validated(mut self) -> Result<Self, AppError> {
        self.name = self.name.trim().to_owned();
        check([name_error(&self.name), description_error(&self.description)])?;
        Ok(self)
    }
}

impl UpdateProjectRequest {
    pub fn validated(mut self) -> Result<Self, AppError> {
        if self.name.is_none() && self.description.is_none() && self.status.is_none() {
            return Err(AppError::BadRequest("send at least one field".into()));
        }
        self.name = self.name.map(|name| name.trim().to_owned());
        check([
            self.name.as_deref().and_then(name_error),
            self.description.as_deref().and_then(description_error),
        ])?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{CreateProjectRequest, UpdateProjectRequest};

    fn create(name: &str, description: String) -> CreateProjectRequest {
        CreateProjectRequest {
            name: name.into(),
            description,
            status: Default::default(),
        }
    }

    #[test]
    fn enforces_the_length_limits() {
        assert!(
            create(&"a".repeat(120), "b".repeat(2000))
                .validated()
                .is_ok()
        );
        assert!(create(&"a".repeat(121), String::new()).validated().is_err());
        assert!(create("   ", String::new()).validated().is_err());
        assert!(create("ok", "b".repeat(2001)).validated().is_err());
        assert!(create("nul\0", String::new()).validated().is_err());
    }

    #[test]
    fn an_update_needs_at_least_one_field() {
        let empty = UpdateProjectRequest {
            name: None,
            description: None,
            status: None,
        };
        assert!(empty.validated().is_err());
    }
}
