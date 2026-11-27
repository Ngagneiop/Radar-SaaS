#![forbid(unsafe_code)]

pub mod auth;
pub mod config;
pub mod connectors;
pub mod db;
pub mod domain;
pub mod error;
pub mod middleware;
pub mod pdf;
pub mod routes;

use std::sync::Arc;

use axum::Router;

use crate::config::AppConfig;
use crate::connectors::ConnectorRegistry;
use crate::db::memory::InMemoryRepository;
use crate::db::postgres::PostgresRepository;
use crate::db::seed::seed_demo_workspace;
use crate::db::{create_pg_pool, run_migrations, Repository};
use crate::error::AppError;
use crate::middleware::rate_limit::RateLimiter;
use crate::routes::build_router;

/// Shared immutable application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub repo: Arc<dyn Repository>,
    pub rate_limiter: RateLimiter,
    pub connectors: Arc<ConnectorRegistry>,
}

impl AppState {
    /// Initializes production or demo application state from validated `AppConfig`.
    pub async fn from_config(config: AppConfig) -> Result<Self, AppError> {
        let config = Arc::new(config);
        let connectors = Arc::new(ConnectorRegistry::from_config(&config)?);
        let rate_limiter = RateLimiter::new(Arc::clone(&config));

        let repo: Arc<dyn Repository> = if config.use_in_memory_store {
            tracing::info!("starting NicheRadar with seeded in-memory store");
            Arc::new(InMemoryRepository::new())
        } else {
            let pool = create_pg_pool(&config).await?;
            run_migrations(&pool).await?;
            Arc::new(PostgresRepository::new(pool))
        };

        seed_demo_workspace(repo.as_ref()).await?;

        Ok(Self {
            config,
            repo,
            rate_limiter,
            connectors,
        })
    }

    /// Initializes a deterministic in-memory state for integration tests.
    pub async fn for_testing(config: AppConfig) -> Result<Self, AppError> {
        let mut test_cfg = config;
        test_cfg.use_in_memory_store = true;
        Self::from_config(test_cfg).await
    }
}

/// Builds the full `NicheRadar` Axum router ready to be served or tested.
pub fn create_app(state: &AppState) -> Router {
    build_router(state)
}
