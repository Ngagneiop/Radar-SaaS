import type {
  DashboardSummary,
  HorizonMetrics,
  HorizonSnapshot,
  NicheRecord,
  NicheStatus,
  NicheView,
  TimeHorizon,
  TimeSeriesPoint,
} from "../types";

const WEIGHT_DEMAND_GROWTH = 0.35;
const WEIGHT_COMPETITION_WEAKNESS = 0.25;
const WEIGHT_WILLINGNESS_TO_PAY = 0.25;
const WEIGHT_RETENTION = 0.15;

function horizonMonths(horizon: TimeHorizon): number {
  switch (horizon) {
    case "90d":
      return 3;
    case "180d":
      return 6;
    case "365d":
      return 12;
  }
}

function pctChange(start: number, end: number): number {
  if (start <= 0) return 0;
  return ((end - start) / start) * 100;
}

function normalizeGrowthToScore(blendedGrowthPct: number): number {
  let score: number;
  if (blendedGrowthPct <= -30) {
    score = 0;
  } else if (blendedGrowthPct < 0) {
    score = 40 * ((blendedGrowthPct + 30) / 30);
  } else if (blendedGrowthPct <= 40) {
    score = 40 + (blendedGrowthPct / 40) * 35;
  } else {
    score = 75 + ((blendedGrowthPct - 40) / 40) * 25;
  }
  return Math.round(Math.max(0, Math.min(100, score)));
}

function classifyStatus(
  score: number,
  blendedGrowthPct: number,
  competitorVelocity: number
): NicheStatus {
  if (score >= 74 && blendedGrowthPct >= 20 && competitorVelocity <= 3.5) {
    return "breakout";
  }
  if (score >= 52 && blendedGrowthPct >= 0) {
    return "trending";
  }
  return "declining";
}

function round1(val: number): number {
  return Math.round(val * 10) / 10;
}

export function computeHorizonMetrics(
  niche: NicheRecord,
  horizon: TimeHorizon
): HorizonMetrics {
  const count = horizonMonths(horizon);
  const series: TimeSeriesPoint[] =
    niche.time_series.length <= count
      ? [...niche.time_series]
      : niche.time_series.slice(niche.time_series.length - count);

  const first = series[0];
  const last = series[series.length - 1];

  const searchGrowth =
    first && last ? pctChange(first.search_volume, last.search_volume) : 0;
  const socialGrowth =
    first && last ? pctChange(first.social_mentions, last.social_mentions) : 0;
  const totalComp = series.reduce((acc, p) => acc + p.new_competitors, 0);
  const competitorVelocity = totalComp / Math.max(1, series.length);

  const blendedGrowth = searchGrowth * 0.7 + socialGrowth * 0.3;
  const demandGrowthScore = normalizeGrowthToScore(blendedGrowth);

  const velocityPenalty =
    competitorVelocity > 3.5
      ? Math.min(18, (competitorVelocity - 3.5) * 4)
      : 0;
  const effectiveCompetitionWeakness = Math.max(
    0,
    Math.min(100, niche.competition_weakness_score - velocityPenalty)
  );

  const weightedScore =
    demandGrowthScore * WEIGHT_DEMAND_GROWTH +
    effectiveCompetitionWeakness * WEIGHT_COMPETITION_WEAKNESS +
    niche.willingness_to_pay_score * WEIGHT_WILLINGNESS_TO_PAY +
    niche.retention_score * WEIGHT_RETENTION;

  const opportunityScore = Math.round(Math.max(0, Math.min(100, weightedScore)));
  const status = classifyStatus(
    opportunityScore,
    blendedGrowth,
    competitorVelocity
  );

  return {
    horizon,
    opportunity_score: opportunityScore,
    status,
    search_growth_pct: round1(searchGrowth),
    social_growth_pct: round1(socialGrowth),
    competitor_velocity: round1(competitorVelocity),
    latest_search_volume: last?.search_volume ?? 0,
    latest_social_mentions: last?.social_mentions ?? 0,
    score_breakdown: {
      demand_growth_score: demandGrowthScore,
      competition_weakness_score: Math.round(effectiveCompetitionWeakness),
      willingness_to_pay_score: niche.willingness_to_pay_score,
      retention_score: niche.retention_score,
    },
    series,
  };
}

function snapshotFor(niche: NicheRecord, horizon: TimeHorizon): HorizonSnapshot {
  const m = computeHorizonMetrics(niche, horizon);
  return {
    horizon,
    opportunity_score: m.opportunity_score,
    status: m.status,
    search_growth_pct: m.search_growth_pct,
    social_growth_pct: m.social_growth_pct,
    competitor_velocity: m.competitor_velocity,
  };
}

export function buildNicheView(
  niche: NicheRecord,
  horizon: TimeHorizon
): NicheView {
  return {
    id: niche.id,
    slug: niche.slug,
    name: niche.name,
    category: niche.category,
    tagline: niche.tagline,
    description: niche.description,
    target_persona: niche.target_persona,
    metrics: computeHorizonMetrics(niche, horizon),
    all_horizons: {
      days_90: snapshotFor(niche, "90d"),
      days_180: snapshotFor(niche, "180d"),
      days_365: snapshotFor(niche, "365d"),
    },
    pricing_matrix: niche.pricing_matrix,
    geo_metrics: niche.geo_metrics,
    competitors: niche.competitors,
    weak_signals: niche.weak_signals,
    mvp_plan: niche.mvp_plan,
    updated_at: niche.updated_at,
  };
}

export function computeDashboardSummary(
  views: NicheView[],
  horizon: TimeHorizon
): DashboardSummary {
  const total = views.length;
  const breakoutCount = views.filter((v) => v.metrics.status === "breakout").length;
  const trendingCount = views.filter((v) => v.metrics.status === "trending").length;
  const decliningCount = views.filter((v) => v.metrics.status === "declining").length;

  const avgScore =
    total === 0
      ? 0
      : round1(
          views.reduce((sum, v) => sum + v.metrics.opportunity_score, 0) / total
        );
  const avgGrowth =
    total === 0
      ? 0
      : round1(
          views.reduce((sum, v) => sum + v.metrics.search_growth_pct, 0) / total
        );

  const sorted = [...views].sort(
    (a, b) => b.metrics.opportunity_score - a.metrics.opportunity_score
  );
  const top = sorted[0];

  return {
    horizon,
    total_niches: total,
    breakout_count: breakoutCount,
    trending_count: trendingCount,
    declining_count: decliningCount,
    avg_opportunity_score: avgScore,
    avg_growth_pct: avgGrowth,
    top_niche_name: top?.name ?? null,
    top_niche_score: top?.metrics.opportunity_score ?? null,
  };
}
