use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::types::{
    CompetitionLevel, NicheId, NicheStatus, OpportunityScore, OrgId, TimeHorizon, UserId, UserRole,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Organization {
    pub id: OrgId,
    pub name: String,
    pub plan: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: UserId,
    pub org_id: OrgId,
    pub email: String,
    pub full_name: String,
    pub password_hash: String,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicUser {
    pub id: UserId,
    pub org_id: OrgId,
    pub email: String,
    pub full_name: String,
    pub role: UserRole,
}

impl From<&User> for PublicUser {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            org_id: user.org_id,
            email: user.email.clone(),
            full_name: user.full_name.clone(),
            role: user.role,
        }
    }
}

/// Single monthly data point for demand, social mentions, and competitor launches.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub month: String,
    pub search_volume: u32,
    pub social_mentions: u32,
    pub new_competitors: u32,
}

/// Strategic pricing tier (Starter / Pro / Scale).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingTier {
    pub name: String,
    pub monthly_price_usd: u32,
    pub annual_price_usd_per_month: u32,
    pub target_customer: String,
    pub key_limits: Vec<String>,
    pub core_features: Vec<String>,
}

/// Complete pricing recommendation for a niche.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingMatrix {
    pub recommended_model: String,
    pub estimated_arpu_usd: u32,
    pub estimated_ltv_usd: u32,
    pub estimated_payback_months: f64,
    pub tiers: Vec<PricingTier>,
    pub monetization_diagnosis: String,
    pub pricing_pitfalls: Vec<String>,
    pub path_to_10k_mrr: String,
}

/// Geographic profitability breakdown (Top 5 countries / regions).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoMetric {
    pub country_code: String,
    pub country_name: String,
    pub demand_share_pct: f64,
    pub avg_arpu_usd: u32,
    pub local_competition: CompetitionLevel,
    pub dominant_channels: Vec<String>,
}

/// Existing competitor profile & weaknesses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompetitorProfile {
    pub name: String,
    pub positioning: String,
    pub starting_price_usd: u32,
    pub key_weakness: String,
}

/// 30-day MVP action plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MvpPlan {
    pub core_features: Vec<String>,
    pub recommended_stack: Vec<String>,
    pub week_1_2_build: String,
    pub week_3_beta: String,
    pub week_4_launch: String,
}

/// Persisted Niche record owned by a specific organization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NicheRecord {
    pub id: NicheId,
    pub org_id: OrgId,
    pub slug: String,
    pub name: String,
    pub category: String,
    pub tagline: String,
    pub description: String,
    pub target_persona: String,
    pub competition_weakness_score: u8,
    pub willingness_to_pay_score: u8,
    pub retention_score: u8,
    pub time_series: Vec<TimeSeriesPoint>,
    pub pricing_matrix: PricingMatrix,
    pub geo_metrics: Vec<GeoMetric>,
    pub competitors: Vec<CompetitorProfile>,
    pub weak_signals: Vec<String>,
    pub mvp_plan: MvpPlan,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Breakdown of the weighted opportunity score (/100).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreBreakdown {
    pub demand_growth_score: u8,
    pub competition_weakness_score: u8,
    pub willingness_to_pay_score: u8,
    pub retention_score: u8,
}

/// Dynamically computed horizon metrics for a niche.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonMetrics {
    pub horizon: TimeHorizon,
    pub opportunity_score: OpportunityScore,
    pub status: NicheStatus,
    pub search_growth_pct: f64,
    pub social_growth_pct: f64,
    pub competitor_velocity: f64,
    pub latest_search_volume: u32,
    pub latest_social_mentions: u32,
    pub score_breakdown: ScoreBreakdown,
    pub series: Vec<TimeSeriesPoint>,
}

/// API response DTO for a niche enriched with dynamic horizon metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NicheView {
    pub id: NicheId,
    pub slug: String,
    pub name: String,
    pub category: String,
    pub tagline: String,
    pub description: String,
    pub target_persona: String,
    pub metrics: HorizonMetrics,
    pub all_horizons: AllHorizonsSummary,
    pub pricing_matrix: PricingMatrix,
    pub geo_metrics: Vec<GeoMetric>,
    pub competitors: Vec<CompetitorProfile>,
    pub weak_signals: Vec<String>,
    pub mvp_plan: MvpPlan,
    pub updated_at: DateTime<Utc>,
}

/// Summary across all three horizons for comparative analysis & PDF reports.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllHorizonsSummary {
    pub days_90: HorizonSnapshot,
    pub days_180: HorizonSnapshot,
    pub days_365: HorizonSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonSnapshot {
    pub horizon: TimeHorizon,
    pub opportunity_score: OpportunityScore,
    pub status: NicheStatus,
    pub search_growth_pct: f64,
    pub social_growth_pct: f64,
    pub competitor_velocity: f64,
}

/// Executive KPI summary for the dashboard header.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub horizon: TimeHorizon,
    pub total_niches: usize,
    pub breakout_count: usize,
    pub trending_count: usize,
    pub declining_count: usize,
    pub avg_opportunity_score: f64,
    pub avg_growth_pct: f64,
    pub top_niche_name: Option<String>,
    pub top_niche_score: Option<u8>,
}
