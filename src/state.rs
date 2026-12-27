use std::{sync::Arc, time::Duration};

use axum::http::HeaderValue;
use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub cors_allowed_origins: Arc<[HeaderValue]>,
}

impl AppState {
    /// Connections are opened on first use, so a cold start does not wait for the database.
    pub fn new(config: &Config) -> Result<Self, sqlx::Error> {
        let db = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .connect_lazy(&config.database_url)?;
        Ok(Self {
            db,
            cors_allowed_origins: config.cors_allowed_origins.as_slice().into(),
        })
    }
}
