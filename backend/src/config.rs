use std::net::IpAddr;
use std::time::Duration;

use ipnet::IpNet;
use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;

/// Errors raised during startup configuration loading & validation (fail-fast).
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    MissingVar(&'static str),
    #[error("invalid value for {name}: {reason}")]
    InvalidVar { name: &'static str, reason: String },
}

/// Validated application configuration.
/// All sensitive credentials are wrapped in `SecretString` so they are never
/// accidentally logged or serialized.
#[derive(Clone)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: SecretString,
    pub database_max_connections: u32,
    pub database_acquire_timeout: Duration,
    pub database_idle_timeout: Duration,
    pub use_in_memory_store: bool,
    pub frontend_url: String,
    pub jwt_secret: SecretString,
    pub jwt_expiration_secs: u64,
    pub ecc_private_key_pem: Option<SecretString>,
    pub cookie_secure: bool,
    pub request_timeout: Duration,
    pub pdf_timeout: Duration,
    pub max_json_body_bytes: usize,
    pub max_pdf_bytes: usize,
    pub rate_limit_auth_per_min: u32,
    pub rate_limit_pdf_per_min: u32,
    pub rate_limit_api_per_min: u32,
    pub trusted_proxies: Vec<IpNet>,
    pub google_trends_api_key: Option<SecretString>,
    pub reddit_client_token: Option<SecretString>,
    pub product_hunt_api_token: Option<SecretString>,
    pub g2_api_token: Option<SecretString>,
}

impl std::fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppConfig")
            .field("server_host", &self.server_host)
            .field("server_port", &self.server_port)
            .field("database_url", &"[REDACTED]")
            .field("database_max_connections", &self.database_max_connections)
            .field("use_in_memory_store", &self.use_in_memory_store)
            .field("frontend_url", &self.frontend_url)
            .field("jwt_secret", &"[REDACTED]")
            .field("jwt_expiration_secs", &self.jwt_expiration_secs)
            .field("cookie_secure", &self.cookie_secure)
            .field("request_timeout", &self.request_timeout)
            .field("pdf_timeout", &self.pdf_timeout)
            .field("max_json_body_bytes", &self.max_json_body_bytes)
            .field("max_pdf_bytes", &self.max_pdf_bytes)
            .field("rate_limit_auth_per_min", &self.rate_limit_auth_per_min)
            .field("rate_limit_pdf_per_min", &self.rate_limit_pdf_per_min)
            .field("rate_limit_api_per_min", &self.rate_limit_api_per_min)
            .field("trusted_proxies_count", &self.trusted_proxies.len())
            .finish_non_exhaustive()
    }
}

impl AppConfig {
    /// Loads and strictly validates configuration from environment variables.
    pub fn from_env() -> Result<Self, ConfigError> {
        let server_host = env_or_default("SERVER_HOST", "127.0.0.1");
        let server_port = parse_env_or_default::<u16>("SERVER_PORT", 8080)?;
        let use_in_memory_store = parse_env_or_default::<bool>("USE_IN_MEMORY_STORE", false)?;

        let database_url_raw = if use_in_memory_store {
            std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://in-memory-unused".to_owned())
        } else {
            required_non_empty("DATABASE_URL")?
        };
        if !use_in_memory_store
            && !database_url_raw.starts_with("postgres://")
            && !database_url_raw.starts_with("postgresql://")
        {
            return Err(ConfigError::InvalidVar {
                name: "DATABASE_URL",
                reason: "must start with postgres:// or postgresql://".to_owned(),
            });
        }

        let database_max_connections = parse_env_or_default::<u32>("DATABASE_MAX_CONNECTIONS", 20)?;
        if database_max_connections == 0 || database_max_connections > 200 {
            return Err(ConfigError::InvalidVar {
                name: "DATABASE_MAX_CONNECTIONS",
                reason: "must be between 1 and 200".to_owned(),
            });
        }

        let database_acquire_timeout_secs =
            parse_env_or_default::<u64>("DATABASE_ACQUIRE_TIMEOUT_SECS", 5)?;
        let database_idle_timeout_secs =
            parse_env_or_default::<u64>("DATABASE_IDLE_TIMEOUT_SECS", 300)?;

        let frontend_url = required_non_empty("FRONTEND_URL")?;
        validate_frontend_origin(&frontend_url)?;

        let jwt_secret_raw = required_non_empty("JWT_SECRET")?;
        if jwt_secret_raw.len() < 32 {
            return Err(ConfigError::InvalidVar {
                name: "JWT_SECRET",
                reason: "must be at least 32 bytes long".to_owned(),
            });
        }

        let jwt_expiration_secs = parse_env_or_default::<u64>("JWT_EXPIRATION_SECS", 3600)?;
        if !(300..=86_400).contains(&jwt_expiration_secs) {
            return Err(ConfigError::InvalidVar {
                name: "JWT_EXPIRATION_SECS",
                reason: "must be between 300 and 86400 seconds".to_owned(),
            });
        }

        let cookie_secure = parse_env_or_default::<bool>("COOKIE_SECURE", true)?;
        let request_timeout_secs = parse_env_or_default::<u64>("REQUEST_TIMEOUT_SECS", 15)?;
        let pdf_timeout_secs = parse_env_or_default::<u64>("PDF_TIMEOUT_SECS", 10)?;
        let max_json_body_bytes = parse_env_or_default::<usize>("MAX_JSON_BODY_BYTES", 65_536)?;
        let max_pdf_bytes = parse_env_or_default::<usize>("MAX_PDF_BYTES", 2_097_152)?;

        let rate_limit_auth_per_min = parse_env_or_default::<u32>("RATE_LIMIT_AUTH_PER_MIN", 5)?;
        let rate_limit_pdf_per_min = parse_env_or_default::<u32>("RATE_LIMIT_PDF_PER_MIN", 10)?;
        let rate_limit_api_per_min = parse_env_or_default::<u32>("RATE_LIMIT_API_PER_MIN", 120)?;

        if rate_limit_auth_per_min == 0
            || rate_limit_pdf_per_min == 0
            || rate_limit_api_per_min == 0
        {
            return Err(ConfigError::InvalidVar {
                name: "RATE_LIMIT_*",
                reason: "rate limits must be strictly positive".to_owned(),
            });
        }

        let trusted_proxies_raw = env_or_default("TRUSTED_PROXIES", "127.0.0.1/32,::1/128");
        let trusted_proxies = parse_trusted_proxies(&trusted_proxies_raw)?;

        Ok(Self {
            server_host,
            server_port,
            database_url: SecretString::from(database_url_raw),
            database_max_connections,
            database_acquire_timeout: Duration::from_secs(database_acquire_timeout_secs),
            database_idle_timeout: Duration::from_secs(database_idle_timeout_secs),
            use_in_memory_store,
            frontend_url,
            jwt_secret: SecretString::from(jwt_secret_raw),
            jwt_expiration_secs,
            ecc_private_key_pem: optional_secret("ECC_PRIVATE_KEY_PEM"),
            cookie_secure,
            request_timeout: Duration::from_secs(request_timeout_secs),
            pdf_timeout: Duration::from_secs(pdf_timeout_secs),
            max_json_body_bytes,
            max_pdf_bytes,
            rate_limit_auth_per_min,
            rate_limit_pdf_per_min,
            rate_limit_api_per_min,
            trusted_proxies,
            google_trends_api_key: optional_secret("GOOGLE_TRENDS_API_KEY"),
            reddit_client_token: optional_secret("REDDIT_CLIENT_TOKEN"),
            product_hunt_api_token: optional_secret("PRODUCT_HUNT_API_TOKEN"),
            g2_api_token: optional_secret("G2_API_TOKEN"),
        })
    }

    /// Checks whether a peer IP belongs to a configured trusted proxy CIDR.
    pub fn is_trusted_proxy(&self, ip: IpAddr) -> bool {
        self.trusted_proxies.iter().any(|net| net.contains(&ip))
    }

    /// Creates a deterministic test configuration without reading process env.
    pub fn for_testing() -> Self {
        Self {
            server_host: "127.0.0.1".to_owned(),
            server_port: 0,
            database_url: SecretString::from("postgres://test-unused".to_owned()),
            database_max_connections: 5,
            database_acquire_timeout: Duration::from_secs(3),
            database_idle_timeout: Duration::from_secs(60),
            use_in_memory_store: true,
            frontend_url: "http://localhost:3000".to_owned(),
            jwt_secret: SecretString::from(
                "test-only-ephemeral-signing-key-with-at-least-32-bytes".to_owned(),
            ),
            jwt_expiration_secs: 3600,
            ecc_private_key_pem: None,
            cookie_secure: false,
            request_timeout: Duration::from_secs(10),
            pdf_timeout: Duration::from_secs(10),
            max_json_body_bytes: 65_536,
            max_pdf_bytes: 2_097_152,
            rate_limit_auth_per_min: 5,
            rate_limit_pdf_per_min: 10,
            rate_limit_api_per_min: 120,
            trusted_proxies: vec![IpNet::new(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 32)
                .unwrap_or_else(|_| IpNet::default())],
            google_trends_api_key: None,
            reddit_client_token: None,
            product_hunt_api_token: None,
            g2_api_token: None,
        }
    }

    /// Exposes JWT secret length only for diagnostics (never the secret itself).
    pub fn jwt_secret_len(&self) -> usize {
        self.jwt_secret.expose_secret().len()
    }
}

fn required_non_empty(name: &'static str) -> Result<String, ConfigError> {
    let value = std::env::var(name).map_err(|_| ConfigError::MissingVar(name))?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::InvalidVar {
            name,
            reason: "cannot be empty".to_owned(),
        });
    }
    Ok(trimmed.to_owned())
}

fn env_or_default(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

fn parse_env_or_default<T>(name: &'static str, default: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match std::env::var(name) {
        Ok(raw) if !raw.trim().is_empty() => {
            raw.trim()
                .parse::<T>()
                .map_err(|err| ConfigError::InvalidVar {
                    name,
                    reason: err.to_string(),
                })
        }
        _ => Ok(default),
    }
}

fn optional_secret(name: &str) -> Option<SecretString> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .map(SecretString::from)
}

fn validate_frontend_origin(origin: &str) -> Result<(), ConfigError> {
    if origin == "*" {
        return Err(ConfigError::InvalidVar {
            name: "FRONTEND_URL",
            reason: "wildcard '*' is forbidden when credentials are enabled".to_owned(),
        });
    }
    if !origin.starts_with("http://") && !origin.starts_with("https://") {
        return Err(ConfigError::InvalidVar {
            name: "FRONTEND_URL",
            reason: "must be an explicit http:// or https:// origin".to_owned(),
        });
    }
    if origin.ends_with('/') {
        return Err(ConfigError::InvalidVar {
            name: "FRONTEND_URL",
            reason: "must not have a trailing slash".to_owned(),
        });
    }
    http::HeaderValue::from_str(origin).map_err(|err| ConfigError::InvalidVar {
        name: "FRONTEND_URL",
        reason: err.to_string(),
    })?;
    Ok(())
}

fn parse_trusted_proxies(raw: &str) -> Result<Vec<IpNet>, ConfigError> {
    let mut nets = Vec::new();
    for entry in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let parsed = entry
            .parse::<IpNet>()
            .map_err(|err| ConfigError::InvalidVar {
                name: "TRUSTED_PROXIES",
                reason: format!("invalid CIDR '{entry}': {err}"),
            })?;
        nets.push(parsed);
    }
    Ok(nets)
}
