use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::auth::extractor::AuthUser;
use crate::domain::models::{
    CompetitorProfile, DashboardSummary, GeoMetric, MvpPlan, NicheRecord, NicheView, PricingMatrix,
    PricingTier, TimeSeriesPoint,
};
use crate::domain::scoring::build_niche_view;
use crate::domain::types::{
    CompetitionLevel, CreateNicheRequest, HorizonQuery, ListNichesQuery, NicheId, NicheStatus,
    UpdateNicheRequest,
};
use crate::error::AppError;
use crate::pdf::generate_market_study_pdf;
use crate::security::reject_trojan_text;
use crate::AppState;

/// `GET /api/v1/dashboard/summary?horizon=90d|180d|365d`
pub async fn dashboard_summary(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HorizonQuery>,
) -> Result<Json<DashboardSummary>, AppError> {
    let records = state.repo.list_niches(auth.org_id).await?;
    let views: Vec<NicheView> = records
        .iter()
        .map(|rec| build_niche_view(rec, query.horizon))
        .collect();

    let total_niches = views.len();
    let breakout_count = views
        .iter()
        .filter(|v| v.metrics.status == NicheStatus::Breakout)
        .count();
    let trending_count = views
        .iter()
        .filter(|v| v.metrics.status == NicheStatus::Trending)
        .count();
    let declining_count = views
        .iter()
        .filter(|v| v.metrics.status == NicheStatus::Declining)
        .count();

    let avg_opportunity_score = if total_niches == 0 {
        0.0
    } else {
        let sum: f64 = views
            .iter()
            .map(|v| f64::from(v.metrics.opportunity_score.value()))
            .sum();
        ((sum / total_niches as f64) * 10.0).round() / 10.0
    };

    let avg_growth_pct = if total_niches == 0 {
        0.0
    } else {
        let sum: f64 = views.iter().map(|v| v.metrics.search_growth_pct).sum();
        ((sum / total_niches as f64) * 10.0).round() / 10.0
    };

    let top = views
        .iter()
        .max_by_key(|v| v.metrics.opportunity_score.value());

    Ok(Json(DashboardSummary {
        horizon: query.horizon,
        total_niches,
        breakout_count,
        trending_count,
        declining_count,
        avg_opportunity_score,
        avg_growth_pct,
        top_niche_name: top.map(|n| n.name.clone()),
        top_niche_score: top.map(|n| n.metrics.opportunity_score.value()),
    }))
}

/// `GET /api/v1/niches?horizon=90d|180d|365d&status=...&category=...&search=...`
pub async fn list_niches(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListNichesQuery>,
) -> Result<Json<Vec<NicheView>>, AppError> {
    query.validate()?;
    let records = state.repo.list_niches(auth.org_id).await?;

    let search_lower = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    let category_lower = query
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let mut views: Vec<NicheView> = records
        .iter()
        .map(|rec| build_niche_view(rec, query.horizon))
        .filter(|view| query.status.map_or(true, |st| view.metrics.status == st))
        .filter(|view| {
            category_lower
                .as_deref()
                .map_or(true, |cat| view.category.to_lowercase().contains(cat))
        })
        .filter(|view| {
            search_lower.as_deref().map_or(true, |term| {
                view.name.to_lowercase().contains(term)
                    || view.tagline.to_lowercase().contains(term)
                    || view.category.to_lowercase().contains(term)
            })
        })
        .collect();

    views.sort_by(|a, b| {
        b.metrics
            .opportunity_score
            .value()
            .cmp(&a.metrics.opportunity_score.value())
    });

    Ok(Json(views))
}

/// `GET /api/v1/niches/{id}?horizon=90d|180d|365d`
pub async fn get_niche(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<HorizonQuery>,
) -> Result<Json<NicheView>, AppError> {
    let niche_id = NicheId(id);
    let record = fetch_org_scoped_niche(&state, auth, niche_id).await?;
    Ok(Json(build_niche_view(&record, query.horizon)))
}

/// `POST /api/v1/niches`
pub async fn create_niche(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: Result<Json<CreateNicheRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<NicheView>), AppError> {
    auth.require_write()?;
    let Json(req) = payload?;
    req.validate()?;
    reject_trojan_text("name", &req.name)?;
    reject_trojan_text("category", &req.category)?;
    reject_trojan_text("tagline", &req.tagline)?;
    reject_trojan_text("description", &req.description)?;
    reject_trojan_text("target_persona", &req.target_persona)?;

    let now = Utc::now();
    let slug = slugify(&req.name);
    let niche = NicheRecord {
        id: NicheId::new(),
        org_id: auth.org_id,
        slug,
        name: req.name.trim().to_owned(),
        category: req.category.trim().to_owned(),
        tagline: req.tagline.trim().to_owned(),
        description: req.description.trim().to_owned(),
        target_persona: req.target_persona.trim().to_owned(),
        competition_weakness_score: req.competition_weakness_score,
        willingness_to_pay_score: req.willingness_to_pay_score,
        retention_score: req.retention_score,
        time_series: default_baseline_series(),
        pricing_matrix: default_pricing_matrix(req.willingness_to_pay_score),
        geo_metrics: default_geo_metrics(),
        competitors: vec![CompetitorProfile {
            name: "Acteur historique generique".to_owned(),
            positioning: "Suite horizontalisee".to_owned(),
            starting_price_usd: 199,
            key_weakness: "UX complexe et faible specialisation verticale.".to_owned(),
        }],
        weak_signals: vec!["Niche ajoutee manuellement pour suivi dans NicheRadar.".to_owned()],
        mvp_plan: MvpPlan {
            core_features: vec![
                "Workflow coeur resolvant la douleur principale".to_owned(),
                "Onboarding self-serve + facturation Stripe".to_owned(),
            ],
            recommended_stack: vec![
                "Rust (Axum + SQLx)".to_owned(),
                "Next.js + Tailwind".to_owned(),
                "PostgreSQL".to_owned(),
            ],
            week_1_2_build: "Developpement du workflow principal et integration paiement."
                .to_owned(),
            week_3_beta: "Pilote avec 5 a 10 clients pilotes issus du persona cible.".to_owned(),
            week_4_launch: "Lancement LinkedIn + Product Hunt + outbound cible.".to_owned(),
        },
        created_at: now,
        updated_at: now,
    };

    let saved = state.repo.create_niche(niche).await?;
    Ok((
        StatusCode::CREATED,
        Json(build_niche_view(
            &saved,
            crate::domain::types::TimeHorizon::Days90,
        )),
    ))
}

/// `PATCH /api/v1/niches/{id}`
pub async fn update_niche(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    payload: Result<Json<UpdateNicheRequest>, JsonRejection>,
) -> Result<Json<NicheView>, AppError> {
    auth.require_write()?;
    let Json(req) = payload?;
    req.validate()?;
    if let Some(ref name) = req.name {
        reject_trojan_text("name", name)?;
    }
    if let Some(ref tagline) = req.tagline {
        reject_trojan_text("tagline", tagline)?;
    }
    if let Some(ref description) = req.description {
        reject_trojan_text("description", description)?;
    }

    let niche_id = NicheId(id);
    let mut record = fetch_org_scoped_niche(&state, auth, niche_id).await?;

    if let Some(name) = req.name {
        name.trim().clone_into(&mut record.name);
    }
    if let Some(tagline) = req.tagline {
        tagline.trim().clone_into(&mut record.tagline);
    }
    if let Some(description) = req.description {
        description.trim().clone_into(&mut record.description);
    }
    if let Some(cw) = req.competition_weakness_score {
        record.competition_weakness_score = cw;
    }
    if let Some(wtp) = req.willingness_to_pay_score {
        record.willingness_to_pay_score = wtp;
    }
    if let Some(ret) = req.retention_score {
        record.retention_score = ret;
    }
    record.updated_at = Utc::now();

    let updated = state.repo.update_niche(record).await?;
    Ok(Json(build_niche_view(
        &updated,
        crate::domain::types::TimeHorizon::Days90,
    )))
}

/// `DELETE /api/v1/niches/{id}`
pub async fn delete_niche(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    auth.require_write()?;
    let niche_id = NicheId(id);
    // Ensure cross-org attempts return 403 Forbidden rather than leaking or deleting.
    let _ = fetch_org_scoped_niche(&state, auth, niche_id).await?;
    state.repo.delete_niche(auth.org_id, niche_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/niches/{id}/report.pdf?horizon=90d|180d|365d`
/// Pure-Rust isolated PDF generation with dedicated timeout, memory cap, and security headers.
pub async fn download_niche_pdf(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<HorizonQuery>,
) -> Result<Response, AppError> {
    let niche_id = NicheId(id);
    let record = fetch_org_scoped_niche(&state, auth, niche_id).await?;
    let view = build_niche_view(&record, query.horizon);
    let max_bytes = state.config.max_pdf_bytes;
    let pdf_timeout = state.config.pdf_timeout;

    let pdf_bytes = tokio::time::timeout(
        pdf_timeout,
        tokio::task::spawn_blocking(move || generate_market_study_pdf(&view, max_bytes)),
    )
    .await
    .map_err(|_| AppError::Timeout)?
    .map_err(|err| AppError::internal(format!("pdf worker join error: {err}")))??;

    let (sha256_hex, ecc_sig_b64) = state.ecc_keys.sign_bytes(&pdf_bytes);

    let mut response = (StatusCode::OK, pdf_bytes).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"nicheradar-etude.pdf\""),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if let Ok(val) = HeaderValue::from_str(&sha256_hex) {
        headers.insert(HeaderName::from_static("x-report-sha256"), val);
    }
    if let Ok(val) = HeaderValue::from_str(&ecc_sig_b64) {
        headers.insert(HeaderName::from_static("x-report-signature-ecc"), val);
    }
    if let Ok(val) = HeaderValue::from_str(state.ecc_keys.fingerprint()) {
        headers.insert(HeaderName::from_static("x-report-key-fingerprint"), val);
    }

    Ok(response)
}

/// Fetches a niche enforcing organization ownership (anti-IDOR).
/// Returns `403 Forbidden` if the niche belongs to another organization,
/// and `404 Not Found` if it does not exist.
async fn fetch_org_scoped_niche(
    state: &AppState,
    auth: AuthUser,
    niche_id: NicheId,
) -> Result<NicheRecord, AppError> {
    if let Some(record) = state.repo.get_niche(auth.org_id, niche_id).await? {
        return Ok(record);
    }
    if state.repo.niche_exists_globally(niche_id).await? {
        tracing::warn!(
            user_id = %auth.user_id,
            org_id = %auth.org_id,
            niche_id = %niche_id,
            "blocked cross-organization IDOR attempt"
        );
        return Err(AppError::Forbidden);
    }
    Err(AppError::NotFound)
}

fn slugify(input: &str) -> String {
    let slug: String = input
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let compact: Vec<&str> = slug.split('-').filter(|s| !s.is_empty()).collect();
    if compact.is_empty() {
        format!("niche-{}", Uuid::new_v4().simple())
    } else {
        compact.join("-")
    }
}

fn default_baseline_series() -> Vec<TimeSeriesPoint> {
    let months = [
        "2025-12", "2026-01", "2026-02", "2026-03", "2026-04", "2026-05", "2026-06", "2026-07",
        "2026-08", "2026-09", "2026-10", "2026-11",
    ];
    months
        .iter()
        .enumerate()
        .map(|(i, m)| TimeSeriesPoint {
            month: (*m).to_owned(),
            search_volume: 1500 + (i as u32) * 350,
            social_mentions: 200 + (i as u32) * 55,
            new_competitors: 1 + (i as u32 % 2),
        })
        .collect()
}

fn default_pricing_matrix(wtp: u8) -> PricingMatrix {
    let base = if wtp >= 75 { 149 } else { 49 };
    let pro = base * 2 + 49;
    let scale = pro * 2 + 99;
    PricingMatrix {
        recommended_model: "Abonnement mensuel/annuel par paliers de valeur".to_owned(),
        estimated_arpu_usd: pro,
        estimated_ltv_usd: pro * 20,
        estimated_payback_months: 2.2,
        tiers: vec![
            PricingTier {
                name: "Starter".to_owned(),
                monthly_price_usd: base,
                annual_price_usd_per_month: (base * 80) / 100,
                target_customer: "TPE / Equipe pilote".to_owned(),
                key_limits: vec!["3 utilisateurs".to_owned(), "1 workspace".to_owned()],
                core_features: vec!["Workflow coeur".to_owned(), "Export PDF".to_owned()],
            },
            PricingTier {
                name: "Pro".to_owned(),
                monthly_price_usd: pro,
                annual_price_usd_per_month: (pro * 80) / 100,
                target_customer: "PME en croissance".to_owned(),
                key_limits: vec!["15 utilisateurs".to_owned(), "Integrations API".to_owned()],
                core_features: vec![
                    "Automatisations avancees".to_owned(),
                    "Support prioritaire".to_owned(),
                ],
            },
            PricingTier {
                name: "Scale".to_owned(),
                monthly_price_usd: scale,
                annual_price_usd_per_month: (scale * 80) / 100,
                target_customer: "ETI / Multi-entites".to_owned(),
                key_limits: vec!["Utilisateurs illimites".to_owned(), "SSO SAML".to_owned()],
                core_features: vec!["SLA dedie".to_owned(), "Audit logs".to_owned()],
            },
        ],
        monetization_diagnosis: "Tarification calibree sur la propension a payer estimee."
            .to_owned(),
        pricing_pitfalls: vec![
            "Eviter un plan gratuit trop genereux qui cannibalise le palier Starter.".to_owned(),
        ],
        path_to_10k_mrr: format!(
            "{} clients sur le palier Pro (${}/mois) pour atteindre 10 000 $/mois.",
            (10_000 / pro.max(1)) + 1,
            pro
        ),
    }
}

fn default_geo_metrics() -> Vec<GeoMetric> {
    vec![
        GeoMetric {
            country_code: "US".to_owned(),
            country_name: "Etats-Unis".to_owned(),
            demand_share_pct: 40.0,
            avg_arpu_usd: 260,
            local_competition: CompetitionLevel::Medium,
            dominant_channels: vec!["LinkedIn".to_owned(), "SEO".to_owned()],
        },
        GeoMetric {
            country_code: "FR".to_owned(),
            country_name: "France".to_owned(),
            demand_share_pct: 22.0,
            avg_arpu_usd: 210,
            local_competition: CompetitionLevel::Low,
            dominant_channels: vec!["LinkedIn".to_owned(), "Cold Email".to_owned()],
        },
        GeoMetric {
            country_code: "DE".to_owned(),
            country_name: "Allemagne".to_owned(),
            demand_share_pct: 16.0,
            avg_arpu_usd: 240,
            local_competition: CompetitionLevel::Low,
            dominant_channels: vec!["SEO".to_owned(), "LinkedIn".to_owned()],
        },
        GeoMetric {
            country_code: "GB".to_owned(),
            country_name: "Royaume-Uni".to_owned(),
            demand_share_pct: 13.0,
            avg_arpu_usd: 230,
            local_competition: CompetitionLevel::Medium,
            dominant_channels: vec!["LinkedIn".to_owned(), "Partenaires".to_owned()],
        },
        GeoMetric {
            country_code: "CA".to_owned(),
            country_name: "Canada".to_owned(),
            demand_share_pct: 9.0,
            avg_arpu_usd: 220,
            local_competition: CompetitionLevel::Low,
            dominant_channels: vec!["Cold Email".to_owned(), "SEO".to_owned()],
        },
    ]
}
