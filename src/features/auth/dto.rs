use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::{AppError, FieldError};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    #[schema(min_length = 1, max_length = 100)]
    pub name: String,
    #[schema(format = "email", max_length = 254)]
    pub email: String,
    #[schema(min_length = 12, max_length = 128)]
    pub password: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, ToSchema)]
pub struct AuthResponse {
    /// Send as `Authorization: Bearer <token>`.
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub user: ProfileResponse,
}

#[derive(Serialize, ToSchema)]
pub struct ProfileResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
    pub permissions: Vec<String>,
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn is_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    value.chars().count() <= 254
        && !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

impl RegisterRequest {
    /// Trims and lowercases the input, then checks every field.
    pub fn validated(mut self) -> Result<Self, AppError> {
        self.name = self.name.trim().to_owned();
        self.email = normalize_email(&self.email);

        let mut errors = Vec::new();
        let mut reject = |field, message| errors.push(FieldError { field, message });
        if !(1..=100).contains(&self.name.chars().count()) || self.name.contains('\0') {
            reject("name", "must be 1 to 100 characters");
        }
        if !is_email(&self.email) {
            reject("email", "must be a valid email address");
        }
        if !(12..=128).contains(&self.password.chars().count()) {
            reject("password", "must be 12 to 128 characters");
        }

        if errors.is_empty() {
            Ok(self)
        } else {
            Err(AppError::Validation(errors))
        }
    }
}

impl LoginRequest {
    /// Only bounds the input: a bad value must look like any wrong credential.
    pub fn validated(mut self) -> Result<Self, AppError> {
        self.email = normalize_email(&self.email);
        if !is_email(&self.email) || self.password.chars().count() > 128 {
            return Err(AppError::InvalidCredentials);
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{RegisterRequest, is_email};

    #[test]
    fn recognises_email_addresses() {
        assert!(is_email("ana@example.com"));
        for value in [
            "ana",
            "@example.com",
            "ana@localhost",
            "a b@example.com",
            "a@@b.co",
        ] {
            assert!(!is_email(value), "{value}");
        }
    }

    #[test]
    fn register_normalizes_and_rejects_short_passwords() {
        let request = |password: &str| RegisterRequest {
            name: "  Ana  ".into(),
            email: " Ana@Example.COM ".into(),
            password: password.into(),
        };
        let valid = request("a-long-enough-password")
            .validated()
            .expect("valid");
        assert_eq!(
            (valid.name.as_str(), valid.email.as_str()),
            ("Ana", "ana@example.com")
        );
        assert!(request("short").validated().is_err());
    }
}
