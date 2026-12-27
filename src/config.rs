use axum::http::{HeaderValue, Uri};

/// Settings read from the environment. Missing values stop the app at startup.
pub struct Config {
    pub database_url: String,
    /// Frontend origins allowed to call the API from a browser. May be empty.
    pub cors_allowed_origins: Vec<HeaderValue>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing required environment variable {0}")]
    Missing(&'static str),
    #[error("invalid origin {0:?}, expected a value like https://example.com")]
    InvalidOrigin(String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            cors_allowed_origins: origins(
                &std::env::var("CORS_ALLOWED_ORIGINS").unwrap_or_default(),
            )?,
        })
    }
}

fn required(name: &'static str) -> Result<String, ConfigError> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or(ConfigError::Missing(name))
}

/// Parses a comma-separated list. Browsers send `Origin` without a path or
/// trailing slash, and `*` is rejected on purpose.
fn origins(list: &str) -> Result<Vec<HeaderValue>, ConfigError> {
    list.split(',')
        .map(|item| item.trim().trim_end_matches('/'))
        .filter(|item| !item.is_empty())
        .map(|item| {
            let invalid = || ConfigError::InvalidOrigin(item.to_owned());
            let uri: Uri = item.parse().map_err(|_| invalid())?;
            let is_origin = matches!(uri.scheme_str(), Some("http" | "https"))
                && uri.authority().is_some()
                && matches!(uri.path(), "" | "/")
                && uri.query().is_none();
            if !is_origin {
                return Err(invalid());
            }
            HeaderValue::from_str(item).map_err(|_| invalid())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::origins;

    #[test]
    fn parses_a_list_and_trims_trailing_slashes() {
        let parsed = origins("http://localhost:3001, https://app.example.com/").expect("valid");
        assert_eq!(parsed, ["http://localhost:3001", "https://app.example.com"]);
    }

    #[test]
    fn empty_means_no_cross_origin_access() {
        assert!(origins("").expect("valid").is_empty());
    }

    #[test]
    fn rejects_wildcards_paths_and_missing_schemes() {
        for value in ["*", "https://example.com/app", "example.com"] {
            assert!(origins(value).is_err(), "{value}");
        }
    }
}
