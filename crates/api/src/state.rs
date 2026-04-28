use sqlx::PgPool;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub pool: PgPool,
}

impl AppState {
    #[must_use]
    pub const fn new(config: AppConfig, pool: PgPool) -> Self {
        Self { config, pool }
    }
}
