use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::error::AppError;

fn hash_sync(password: &str) -> Result<String, AppError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| AppError::Internal(format!("hash password: {error}")))
}

fn verify_sync(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

/// Argon2 is CPU-bound, so it runs outside the async workers.
pub async fn hash(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || hash_sync(&password))
        .await
        .map_err(|error| AppError::Internal(format!("hash task: {error}")))?
}

/// With no stored hash, a dummy one is checked so that an unknown email takes
/// as long as a wrong password.
pub async fn verify(password: String, stored: Option<String>) -> Result<bool, AppError> {
    static DUMMY: LazyLock<String> =
        LazyLock::new(|| hash_sync("dummy-password").unwrap_or_default());

    tokio::task::spawn_blocking(move || match stored {
        Some(stored) => verify_sync(&password, &stored),
        None => {
            verify_sync(&password, &DUMMY);
            false
        }
    })
    .await
    .map_err(|error| AppError::Internal(format!("verify task: {error}")))
}

#[cfg(test)]
mod tests {
    use super::{hash, verify};

    #[tokio::test]
    async fn verifies_only_the_right_password() {
        let stored = hash("correct-horse-battery".into()).await.expect("hash");
        assert!(stored.starts_with("$argon2id$"));
        let check = |password: &str, stored| verify(password.into(), stored);
        assert!(
            check("correct-horse-battery", Some(stored.clone()))
                .await
                .expect("ok")
        );
        assert!(
            !check("wrong-password-here", Some(stored))
                .await
                .expect("ok")
        );
        assert!(!check("dummy-password", None).await.expect("ok"));
    }
}
