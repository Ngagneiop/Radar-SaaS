use crate::domain::models::{
    AllHorizonsSummary, HorizonMetrics, HorizonSnapshot, NicheRecord, NicheView, ScoreBreakdown,
    TimeSeriesPoint,
};
use crate::domain::types::{NicheStatus, OpportunityScore, TimeHorizon};

/// Weighted scoring engine:
/// - Demand Growth:        35%
/// - Competition Weakness: 25%
/// - Willingness to Pay:   25%
/// - Estimated Retention:  15%
const WEIGHT_DEMAND_GROWTH: f64 = 0.35;
const WEIGHT_COMPETITION_WEAKNESS: f64 = 0.25;
const WEIGHT_WILLINGNESS_TO_PAY: f64 = 0.25;
const WEIGHT_RETENTION: f64 = 0.15;

/// Computes dynamic metrics for a niche over the chosen time horizon (`90d` / `180d` / `365d`).
pub fn compute_horizon_metrics(niche: &NicheRecord, horizon: TimeHorizon) -> HorizonMetrics {
    let window_len = horizon.months();
    let series = slice_tail(&niche.time_series, window_len);

    let (search_growth_pct, social_growth_pct, competitor_velocity, latest_search, latest_social) =
        compute_series_stats(&series);

    // Map combined demand momentum (70% search growth + 30% social growth) into 0..=100.
    // -30% or worse -> 0; 0% -> 40; +40% -> 75; +80%+ -> 100.
    let blended_growth = search_growth_pct * 0.70 + social_growth_pct * 0.30;
    let demand_growth_score = normalize_growth_to_score(blended_growth);

    // Competitor crowding penalty when velocity is high (> 3.5 new entrants/month).
    let velocity_penalty = if competitor_velocity > 3.5 {
        ((competitor_velocity - 3.5) * 4.0).min(18.0)
    } else {
        0.0
    };

    let effective_competition_weakness =
        (f64::from(niche.competition_weakness_score) - velocity_penalty).clamp(0.0, 100.0);

    let weighted_score = f64::from(demand_growth_score) * WEIGHT_DEMAND_GROWTH
        + effective_competition_weakness * WEIGHT_COMPETITION_WEAKNESS
        + f64::from(niche.willingness_to_pay_score) * WEIGHT_WILLINGNESS_TO_PAY
        + f64::from(niche.retention_score) * WEIGHT_RETENTION;

    let opportunity_score = OpportunityScore::clamped(weighted_score);
    let status = classify_status(opportunity_score, blended_growth, competitor_velocity);

    HorizonMetrics {
        horizon,
        opportunity_score,
        status,
        search_growth_pct: round_one_decimal(search_growth_pct),
        social_growth_pct: round_one_decimal(social_growth_pct),
        competitor_velocity: round_one_decimal(competitor_velocity),
        latest_search_volume: latest_search,
        latest_social_mentions: latest_social,
        score_breakdown: ScoreBreakdown {
            demand_growth_score,
            competition_weakness_score: effective_competition_weakness.round() as u8,
            willingness_to_pay_score: niche.willingness_to_pay_score,
            retention_score: niche.retention_score,
        },
        series,
    }
}

/// Converts a `NicheRecord` into a full `NicheView` for a given horizon.
pub fn build_niche_view(niche: &NicheRecord, horizon: TimeHorizon) -> NicheView {
    let metrics = compute_horizon_metrics(niche, horizon);
    let snap_90 = snapshot_for(niche, TimeHorizon::Days90);
    let snap_180 = snapshot_for(niche, TimeHorizon::Days180);
    let snap_365 = snapshot_for(niche, TimeHorizon::Days365);

    NicheView {
        id: niche.id,
        slug: niche.slug.clone(),
        name: niche.name.clone(),
        category: niche.category.clone(),
        tagline: niche.tagline.clone(),
        description: niche.description.clone(),
        target_persona: niche.target_persona.clone(),
        metrics,
        all_horizons: AllHorizonsSummary {
            days_90: snap_90,
            days_180: snap_180,
            days_365: snap_365,
        },
        pricing_matrix: niche.pricing_matrix.clone(),
        geo_metrics: niche.geo_metrics.clone(),
        competitors: niche.competitors.clone(),
        weak_signals: niche.weak_signals.clone(),
        mvp_plan: niche.mvp_plan.clone(),
        updated_at: niche.updated_at,
    }
}

fn snapshot_for(niche: &NicheRecord, horizon: TimeHorizon) -> HorizonSnapshot {
    let m = compute_horizon_metrics(niche, horizon);
    HorizonSnapshot {
        horizon,
        opportunity_score: m.opportunity_score,
        status: m.status,
        search_growth_pct: m.search_growth_pct,
        social_growth_pct: m.social_growth_pct,
        competitor_velocity: m.competitor_velocity,
    }
}

fn slice_tail(points: &[TimeSeriesPoint], count: usize) -> Vec<TimeSeriesPoint> {
    if points.len() <= count {
        return points.to_vec();
    }
    let start = points.len().saturating_sub(count);
    points[start..].to_vec()
}

fn compute_series_stats(series: &[TimeSeriesPoint]) -> (f64, f64, f64, u32, u32) {
    let (Some(first), Some(last)) = (series.first(), series.last()) else {
        return (0.0, 0.0, 0.0, 0, 0);
    };

    let search_growth = pct_change(
        f64::from(first.search_volume),
        f64::from(last.search_volume),
    );
    let social_growth = pct_change(
        f64::from(first.social_mentions),
        f64::from(last.social_mentions),
    );

    let total_competitors: u32 = series.iter().map(|p| p.new_competitors).sum();
    let months = series.len().max(1) as f64;
    let competitor_velocity = f64::from(total_competitors) / months;

    (
        search_growth,
        social_growth,
        competitor_velocity,
        last.search_volume,
        last.social_mentions,
    )
}

fn pct_change(start: f64, end: f64) -> f64 {
    if start <= 0.0 {
        return 0.0;
    }
    ((end - start) / start) * 100.0
}

fn normalize_growth_to_score(blended_growth_pct: f64) -> u8 {
    let score = if blended_growth_pct <= -30.0 {
        0.0
    } else if blended_growth_pct < 0.0 {
        40.0 * ((blended_growth_pct + 30.0) / 30.0)
    } else if blended_growth_pct <= 40.0 {
        40.0 + (blended_growth_pct / 40.0) * 35.0
    } else {
        75.0 + ((blended_growth_pct - 40.0) / 40.0) * 25.0
    };

    score.round().clamp(0.0, 100.0) as u8
}

fn classify_status(
    score: OpportunityScore,
    blended_growth_pct: f64,
    competitor_velocity: f64,
) -> NicheStatus {
    let s = score.value();
    if s >= 74 && blended_growth_pct >= 20.0 && competitor_velocity <= 3.5 {
        NicheStatus::Breakout
    } else if s >= 52 && blended_growth_pct >= 0.0 {
        NicheStatus::Trending
    } else {
        NicheStatus::Declining
    }
}

fn round_one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::seed::seeded_niches;
    use crate::domain::types::OrgId;

    #[test]
    fn scoring_recalculates_dynamically_across_horizons() {
        let niches = seeded_niches(OrgId::new());
        assert!(niches.len() >= 12);

        for niche in &niches {
            let m90 = compute_horizon_metrics(niche, TimeHorizon::Days90);
            let m180 = compute_horizon_metrics(niche, TimeHorizon::Days180);
            let m365 = compute_horizon_metrics(niche, TimeHorizon::Days365);

            assert_eq!(m90.series.len(), 3);
            assert_eq!(m180.series.len(), 6);
            assert_eq!(m365.series.len(), 12);
            assert!(m90.opportunity_score.value() <= 100);
            assert!(m180.opportunity_score.value() <= 100);
            assert!(m365.opportunity_score.value() <= 100);
        }
    }
}
