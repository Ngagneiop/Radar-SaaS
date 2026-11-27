pub mod auth;
pub mod health;
pub mod niches;

use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use axum::middleware;
use axum::routing::{get, post};
use axum::Router;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::middleware::rate_limit::{rate_limit_middleware, RateLimitTier, TieredRateLimit};
use crate::middleware::security::{
    cache_control_no_store_layer, catch_panic_layer, coop_layer, corp_layer, cors_layer, csp_layer,
    hsts_layer, permissions_policy_layer, referrer_policy_layer, request_id_middleware,
    x_content_type_options_layer, x_frame_options_layer,
};
use crate::AppState;

/// Assembles the hardened `NicheRadar` HTTP router with defense-in-depth layers:
/// - Asymmetric ECC P-256 (`ES256`) JWT authentication & PDF cryptographic signing
/// - Tiered rate limiting (Auth strict, PDF dedicated, API standard) + account lockout
/// - Trojan Source (CVE-2021-42574) input rejection & strict `deny_unknown_fields`
/// - Strict JSON body size limit (`MAX_JSON_BODY_BYTES`, default 64 KB)
/// - Request timeouts & per-request `X-Request-Id` audit traceability
/// - Restrictive CORS (explicit `FRONTEND_URL`)
/// - Hardened security response headers (`nosniff`, `DENY`, `CSP`, `Referrer-Policy`, `HSTS`,
///   `Permissions-Policy`, `COOP`, `CORP`, `Cache-Control: no-store`)
/// - Custom `CatchPanicLayer` returning sanitized 500 JSON
pub fn build_router(state: &AppState) -> Router {
    let auth_limit = TieredRateLimit {
        limiter: state.rate_limiter.clone(),
        tier: RateLimitTier::Auth,
    };
    let pdf_limit = TieredRateLimit {
        limiter: state.rate_limiter.clone(),
        tier: RateLimitTier::Pdf,
    };
    let api_limit = TieredRateLimit {
        limiter: state.rate_limiter.clone(),
        tier: RateLimitTier::Api,
    };

    let auth_routes = Router::new()
        .route("/api/v1/auth/register", post(auth::register))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/logout", post(auth::logout))
        .layer(middleware::from_fn_with_state(
            auth_limit,
            rate_limit_middleware,
        ));

    let pdf_routes = Router::new()
        .route(
            "/api/v1/niches/:id/report.pdf",
            get(niches::download_niche_pdf),
        )
        .layer(middleware::from_fn_with_state(
            pdf_limit,
            rate_limit_middleware,
        ));

    let api_routes = Router::new()
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/dashboard/summary", get(niches::dashboard_summary))
        .route(
            "/api/v1/niches",
            get(niches::list_niches).post(niches::create_niche),
        )
        .route(
            "/api/v1/niches/:id",
            get(niches::get_niche)
                .patch(niches::update_niche)
                .delete(niches::delete_niche),
        )
        .layer(middleware::from_fn_with_state(
            api_limit,
            rate_limit_middleware,
        ));

    Router::new()
        .route("/health", get(health::health_check))
        .route(
            "/api/v1/security/public-key",
            get(health::security_public_key),
        )
        .merge(auth_routes)
        .merge(pdf_routes)
        .merge(api_routes)
        .with_state(state.clone())
        .layer(DefaultBodyLimit::max(state.config.max_json_body_bytes))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            state.config.request_timeout,
        ))
        .layer(cors_layer(&state.config))
        .layer(x_content_type_options_layer())
        .layer(x_frame_options_layer())
        .layer(csp_layer())
        .layer(referrer_policy_layer())
        .layer(hsts_layer())
        .layer(permissions_policy_layer())
        .layer(coop_layer())
        .layer(corp_layer())
        .layer(cache_control_no_store_layer())
        .layer(middleware::from_fn(request_id_middleware))
        .layer(TraceLayer::new_for_http())
        .layer(catch_panic_layer())
}
