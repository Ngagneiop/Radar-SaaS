pub mod memory;
pub mod postgres;
pub mod seed;

use async_trait::async_trait;
use secrecy::ExposeSecret;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::config::AppConfig;
use crate::domain::models::{NicheRecord, Organization, User};
use crate::domain::types::{NicheId, OrgId, UserId};
use crate::error::AppError;

/// Creates a bounded PostgreSQL connection pool with TLS support via `sslmode`.
pub async fn create_pg_pool(config: &AppConfig) -> Result<PgPool, AppError> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(config.database_acquire_timeout)
        .idle_timeout(config.database_idle_timeout)
        .connect(config.database_url.expose_secret())
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "failed to connect to PostgreSQL");
            AppError::internal("database connection failed")
        })
}

/// Runs embedded `SQLx` migrations against PostgreSQL.
pub async fn run_migrations(pool: &PgPool) -> Result<(), AppError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "database migration failed");
            AppError::internal("database migration failed")
        })
}

/// Storage abstraction enforcing organization-scoped access (`org_id`) on every niche operation.
#[async_trait]
pub trait Repository: Send + Sync {
    async fn create_organization(&self, org: Organization) -> Result<Organization, AppError>;
    async fn find_organization(&self, org_id: OrgId) -> Result<Option<Organization>, AppError>;

    async fn create_user(&self, user: User) -> Result<User, AppError>;
    async fn find_user_by_email(&self, email: &str) -> Result<Option<User>, AppError>;
    async fn find_user_by_id(&self, user_id: UserId) -> Result<Option<User>, AppError>;

    async fn list_niches(&self, org_id: OrgId) -> Result<Vec<NicheRecord>, AppError>;
    async fn get_niche(
        &self,
        org_id: OrgId,
        niche_id: NicheId,
    ) -> Result<Option<NicheRecord>, AppError>;
    async fn niche_exists_globally(&self, niche_id: NicheId) -> Result<bool, AppError>;
    async fn create_niche(&self, niche: NicheRecord) -> Result<NicheRecord, AppError>;
    async fn update_niche(&self, niche: NicheRecord) -> Result<NicheRecord, AppError>;
    async fn delete_niche(&self, org_id: OrgId, niche_id: NicheId) -> Result<bool, AppError>;
}
