export type TimeHorizon = "90d" | "180d" | "365d";

export type NicheStatus = "breakout" | "trending" | "declining";

export type CompetitionLevel = "low" | "medium" | "high";

export interface TimeSeriesPoint {
  month: string;
  search_volume: number;
  social_mentions: number;
  new_competitors: number;
}

export interface ScoreBreakdown {
  demand_growth_score: number;
  competition_weakness_score: number;
  willingness_to_pay_score: number;
  retention_score: number;
}

export interface HorizonMetrics {
  horizon: TimeHorizon;
  opportunity_score: number;
  status: NicheStatus;
  search_growth_pct: number;
  social_growth_pct: number;
  competitor_velocity: number;
  latest_search_volume: number;
  latest_social_mentions: number;
  score_breakdown: ScoreBreakdown;
  series: TimeSeriesPoint[];
}

export interface HorizonSnapshot {
  horizon: TimeHorizon;
  opportunity_score: number;
  status: NicheStatus;
  search_growth_pct: number;
  social_growth_pct: number;
  competitor_velocity: number;
}

export interface AllHorizonsSummary {
  days_90: HorizonSnapshot;
  days_180: HorizonSnapshot;
  days_365: HorizonSnapshot;
}

export interface PricingTier {
  name: string;
  monthly_price_usd: number;
  annual_price_usd_per_month: number;
  target_customer: string;
  key_limits: string[];
  core_features: string[];
}

export interface PricingMatrix {
  recommended_model: string;
  estimated_arpu_usd: number;
  estimated_ltv_usd: number;
  estimated_payback_months: number;
  tiers: PricingTier[];
  monetization_diagnosis: string;
  pricing_pitfalls: string[];
  path_to_10k_mrr: string;
}

export interface GeoMetric {
  country_code: string;
  country_name: string;
  demand_share_pct: number;
  avg_arpu_usd: number;
  local_competition: CompetitionLevel;
  dominant_channels: string[];
}

export interface CompetitorProfile {
  name: string;
  positioning: string;
  starting_price_usd: number;
  key_weakness: string;
}

export interface MvpPlan {
  core_features: string[];
  recommended_stack: string[];
  week_1_2_build: string;
  week_3_beta: string;
  week_4_launch: string;
}

export interface NicheRecord {
  id: string;
  slug: string;
  name: string;
  category: string;
  tagline: string;
  description: string;
  target_persona: string;
  competition_weakness_score: number;
  willingness_to_pay_score: number;
  retention_score: number;
  time_series: TimeSeriesPoint[];
  pricing_matrix: PricingMatrix;
  geo_metrics: GeoMetric[];
  competitors: CompetitorProfile[];
  weak_signals: string[];
  mvp_plan: MvpPlan;
  updated_at: string;
}

export interface NicheView {
  id: string;
  slug: string;
  name: string;
  category: string;
  tagline: string;
  description: string;
  target_persona: string;
  metrics: HorizonMetrics;
  all_horizons: AllHorizonsSummary;
  pricing_matrix: PricingMatrix;
  geo_metrics: GeoMetric[];
  competitors: CompetitorProfile[];
  weak_signals: string[];
  mvp_plan: MvpPlan;
  updated_at: string;
}

export interface DashboardSummary {
  horizon: TimeHorizon;
  total_niches: number;
  breakout_count: number;
  trending_count: number;
  declining_count: number;
  avg_opportunity_score: number;
  avg_growth_pct: number;
  top_niche_name: string | null;
  top_niche_score: number | null;
}
