use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::db::Repository;
use crate::domain::models::{
    CompetitorProfile, GeoMetric, MvpPlan, NicheRecord, Organization, PricingMatrix,
    TimeSeriesPoint, User,
};
use crate::domain::types::{NicheId, OrgId, UserId, UserRole};
use crate::error::AppError;

/// PostgreSQL repository using exclusively parameterized `SQLx` queries.
/// String concatenation in SQL is strictly forbidden.
#[derive(Clone)]
pub struct PostgresRepository {
    pool: PgPool,
}

impl PostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct OrgRow {
    id: Uuid,
    name: String,
    plan: String,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    org_id: Uuid,
    email: String,
    full_name: String,
    password_hash: String,
    role: String,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct NicheRow {
    id: Uuid,
    org_id: Uuid,
    slug: String,
    name: String,
    category: String,
    tagline: String,
    description: String,
    target_persona: String,
    competition_weakness_score: i16,
    willingness_to_pay_score: i16,
    retention_score: i16,
    time_series: Json<Vec<TimeSeriesPoint>>,
    pricing_matrix: Json<PricingMatrix>,
    geo_metrics: Json<Vec<GeoMetric>>,
    competitors: Json<Vec<CompetitorProfile>>,
    weak_signals: Json<Vec<String>>,
    mvp_plan: Json<MvpPlan>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<UserRow> for User {
    type Error = AppError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let role = UserRole::parse(&row.role)
            .ok_or_else(|| AppError::internal("invalid user role in database"))?;
        Ok(Self {
            id: UserId(row.id),
            org_id: OrgId(row.org_id),
            email: row.email,
            full_name: row.full_name,
            password_hash: row.password_hash,
            role,
            created_at: row.created_at,
        })
    }
}

impl From<NicheRow> for NicheRecord {
    fn from(row: NicheRow) -> Self {
        Self {
            id: NicheId(row.id),
            org_id: OrgId(row.org_id),
            slug: row.slug,
            name: row.name,
            category: row.category,
            tagline: row.tagline,
            description: row.description,
            target_persona: row.target_persona,
            competition_weakness_score: row.competition_weakness_score.clamp(0, 100) as u8,
            willingness_to_pay_score: row.willingness_to_pay_score.clamp(0, 100) as u8,
            retention_score: row.retention_score.clamp(0, 100) as u8,
            time_series: row.time_series.0,
            pricing_matrix: row.pricing_matrix.0,
            geo_metrics: row.geo_metrics.0,
            competitors: row.competitors.0,
            weak_signals: row.weak_signals.0,
            mvp_plan: row.mvp_plan.0,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl Repository for PostgresRepository {
    async fn create_organization(&self, org: Organization) -> Result<Organization, AppError> {
        sqlx::query(
            "INSERT INTO organizations (id, name, plan, created_at) VALUES ($1, $2, $3, $4)",
        )
        .bind(org.id.into_inner())
        .bind(&org.name)
        .bind(&org.plan)
        .bind(org.created_at)
        .execute(&self.pool)
        .await?;
        Ok(org)
    }

    async fn find_organization(&self, org_id: OrgId) -> Result<Option<Organization>, AppError> {
        let row = sqlx::query_as::<_, OrgRow>(
            "SELECT id, name, plan, created_at FROM organizations WHERE id = $1",
        )
        .bind(org_id.into_inner())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| Organization {
            id: OrgId(r.id),
            name: r.name,
            plan: r.plan,
            created_at: r.created_at,
        }))
    }

    async fn create_user(&self, user: User) -> Result<User, AppError> {
        sqlx::query(
            "INSERT INTO users (id, org_id, email, full_name, password_hash, role, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(user.id.into_inner())
        .bind(user.org_id.into_inner())
        .bind(&user.email)
        .bind(&user.full_name)
        .bind(&user.password_hash)
        .bind(user.role.as_str())
        .bind(user.created_at)
        .execute(&self.pool)
        .await?;
        Ok(user)
    }

    async fn find_user_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, org_id, email, full_name, password_hash, role, created_at \
             FROM users WHERE LOWER(email) = LOWER($1)",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;
        row.map(User::try_from).transpose()
    }

    async fn find_user_by_id(&self, user_id: UserId) -> Result<Option<User>, AppError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, org_id, email, full_name, password_hash, role, created_at \
             FROM users WHERE id = $1",
        )
        .bind(user_id.into_inner())
        .fetch_optional(&self.pool)
        .await?;
        row.map(User::try_from).transpose()
    }

    async fn list_niches(&self, org_id: OrgId) -> Result<Vec<NicheRecord>, AppError> {
        let rows = sqlx::query_as::<_, NicheRow>(
            "SELECT id, org_id, slug, name, category, tagline, description, target_persona, \
             competition_weakness_score, willingness_to_pay_score, retention_score, \
             time_series, pricing_matrix, geo_metrics, competitors, weak_signals, mvp_plan, \
             created_at, updated_at \
             FROM niches WHERE org_id = $1 ORDER BY updated_at DESC",
        )
        .bind(org_id.into_inner())
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(NicheRecord::from).collect())
    }

    async fn get_niche(
        &self,
        org_id: OrgId,
        niche_id: NicheId,
    ) -> Result<Option<NicheRecord>, AppError> {
        let row = sqlx::query_as::<_, NicheRow>(
            "SELECT id, org_id, slug, name, category, tagline, description, target_persona, \
             competition_weakness_score, willingness_to_pay_score, retention_score, \
             time_series, pricing_matrix, geo_metrics, competitors, weak_signals, mvp_plan, \
             created_at, updated_at \
             FROM niches WHERE org_id = $1 AND id = $2",
        )
        .bind(org_id.into_inner())
        .bind(niche_id.into_inner())
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(NicheRecord::from))
    }

    async fn niche_exists_globally(&self, niche_id: NicheId) -> Result<bool, AppError> {
        let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM niches WHERE id = $1 LIMIT 1")
            .bind(niche_id.into_inner())
            .fetch_optional(&self.pool)
            .await?;
        Ok(exists.is_some())
    }

    async fn create_niche(&self, niche: NicheRecord) -> Result<NicheRecord, AppError> {
        sqlx::query(
            "INSERT INTO niches (\
                id, org_id, slug, name, category, tagline, description, target_persona, \
                competition_weakness_score, willingness_to_pay_score, retention_score, \
                time_series, pricing_matrix, geo_metrics, competitors, weak_signals, mvp_plan, \
                created_at, updated_at\
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19)",
        )
        .bind(niche.id.into_inner())
        .bind(niche.org_id.into_inner())
        .bind(&niche.slug)
        .bind(&niche.name)
        .bind(&niche.category)
        .bind(&niche.tagline)
        .bind(&niche.description)
        .bind(&niche.target_persona)
        .bind(i16::from(niche.competition_weakness_score))
        .bind(i16::from(niche.willingness_to_pay_score))
        .bind(i16::from(niche.retention_score))
        .bind(Json(&niche.time_series))
        .bind(Json(&niche.pricing_matrix))
        .bind(Json(&niche.geo_metrics))
        .bind(Json(&niche.competitors))
        .bind(Json(&niche.weak_signals))
        .bind(Json(&niche.mvp_plan))
        .bind(niche.created_at)
        .bind(niche.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(niche)
    }

    async fn update_niche(&self, niche: NicheRecord) -> Result<NicheRecord, AppError> {
        sqlx::query(
            "UPDATE niches SET \
                name = $3, tagline = $4, description = $5, \
                competition_weakness_score = $6, willingness_to_pay_score = $7, \
                retention_score = $8, updated_at = $9 \
             WHERE org_id = $1 AND id = $2",
        )
        .bind(niche.org_id.into_inner())
        .bind(niche.id.into_inner())
        .bind(&niche.name)
        .bind(&niche.tagline)
        .bind(&niche.description)
        .bind(i16::from(niche.competition_weakness_score))
        .bind(i16::from(niche.willingness_to_pay_score))
        .bind(i16::from(niche.retention_score))
        .bind(niche.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(niche)
    }

    async fn delete_niche(&self, org_id: OrgId, niche_id: NicheId) -> Result<bool, AppError> {
        let res = sqlx::query("DELETE FROM niches WHERE org_id = $1 AND id = $2")
            .bind(org_id.into_inner())
            .bind(niche_id.into_inner())
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }
}
