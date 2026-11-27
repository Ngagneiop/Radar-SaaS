use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Instant;

use axum::extract::{ConnectInfo, Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use dashmap::DashMap;

use crate::config::AppConfig;
use crate::error::AppError;

/// Route sensitivity tiers for granular rate limiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RateLimitTier {
    /// Strict limit for auth endpoints (default: 5 req/min per IP).
    Auth,
    /// Dedicated limit for CPU/memory-intensive PDF generation (default: 10 req/min per user/IP).
    Pdf,
    /// Standard limit for read/write API endpoints (default: 120 req/min).
    Api,
}

#[derive(Debug, Clone)]
struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
}

/// Thread-safe, lock-free token-bucket rate limiter.
#[derive(Clone)]
pub struct RateLimiter {
    buckets: Arc<DashMap<String, TokenBucket>>,
    auth_per_min: u32,
    pdf_per_min: u32,
    api_per_min: u32,
    config: Arc<AppConfig>,
}

impl RateLimiter {
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self {
            buckets: Arc::new(DashMap::new()),
            auth_per_min: config.rate_limit_auth_per_min,
            pdf_per_min: config.rate_limit_pdf_per_min,
            api_per_min: config.rate_limit_api_per_min,
            config,
        }
    }

    fn capacity_for(&self, tier: RateLimitTier) -> f64 {
        match tier {
            RateLimitTier::Auth => f64::from(self.auth_per_min),
            RateLimitTier::Pdf => f64::from(self.pdf_per_min),
            RateLimitTier::Api => f64::from(self.api_per_min),
        }
    }

    /// Consumes one token for `(tier, key)`.
    /// Returns `Ok(())` if allowed, or `Err(retry_after_secs)` if throttled.
    pub fn check(&self, tier: RateLimitTier, key: &str) -> Result<(), u64> {
        let capacity = self.capacity_for(tier);
        let refill_per_sec = capacity / 60.0;
        let now = Instant::now();
        let composite_key = format!("{tier:?}:{key}");

        let mut entry = self.buckets.entry(composite_key).or_insert(TokenBucket {
            tokens: capacity,
            last_refill: now,
        });

        let elapsed = now.duration_since(entry.last_refill).as_secs_f64();
        entry.tokens = (entry.tokens + elapsed * refill_per_sec).min(capacity);
        entry.last_refill = now;

        if entry.tokens >= 1.0 {
            entry.tokens -= 1.0;
            Ok(())
        } else {
            let missing = 1.0 - entry.tokens;
            let wait_secs = (missing / refill_per_sec).ceil().max(1.0) as u64;
            Err(wait_secs)
        }
    }

    /// Extracts the client IP securely:
    /// Only trusts `X-Forwarded-For` when the direct peer IP is in `TRUSTED_PROXIES`.
    pub fn extract_client_ip(&self, req: &Request) -> String {
        let peer_ip: Option<IpAddr> = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0.ip());

        if let Some(ip) = peer_ip {
            if self.config.is_trusted_proxy(ip) {
                if let Some(forwarded) = req
                    .headers()
                    .get("x-forwarded-for")
                    .and_then(|v| v.to_str().ok())
                {
                    if let Some(first_ip) = forwarded
                        .split(',')
                        .next()
                        .map(str::trim)
                        .and_then(|s| s.parse::<IpAddr>().ok())
                    {
                        return first_ip.to_string();
                    }
                }
            }
            return ip.to_string();
        }

        // Fallback when running under in-process test harness without ConnectInfo:
        // check X-Forwarded-For only if localhost is a trusted proxy.
        if self
            .config
            .is_trusted_proxy(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
        {
            if let Some(forwarded) = req
                .headers()
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
            {
                if let Some(first_ip) = forwarded
                    .split(',')
                    .next()
                    .map(str::trim)
                    .and_then(|s| s.parse::<IpAddr>().ok())
                {
                    return first_ip.to_string();
                }
            }
        }

        "127.0.0.1".to_owned()
    }
}

/// State wrapper binding a `RateLimiter` to a specific `RateLimitTier`.
#[derive(Clone)]
pub struct TieredRateLimit {
    pub limiter: RateLimiter,
    pub tier: RateLimitTier,
}

/// Axum middleware enforcing granular rate limiting with `429` + `Retry-After`.
pub async fn rate_limit_middleware(
    State(state): State<TieredRateLimit>,
    req: Request,
    next: Next,
) -> Response {
    let key = state.limiter.extract_client_ip(&req);
    match state.limiter.check(state.tier, &key) {
        Ok(()) => next.run(req).await,
        Err(retry_after_secs) => {
            tracing::warn!(
                tier = ?state.tier,
                client_key = %key,
                retry_after_secs,
                "rate limit exceeded"
            );
            AppError::RateLimited { retry_after_secs }.into_response()
        }
    }
}
