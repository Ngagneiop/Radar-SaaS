use std::time::Duration;

use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::config::AppConfig;
use crate::error::AppError;

/// Normalized external market signal returned by a connector.
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ExternalSignal {
    #[validate(length(min = 2, max = 40))]
    pub source: String,
    #[validate(length(min = 2, max = 120))]
    pub keyword: String,
    #[validate(range(min = 0, max = 100))]
    pub interest_index: u8,
    pub mentions_30d: u32,
}

#[async_trait]
pub trait MarketConnector: Send + Sync {
    fn source_name(&self) -> &'static str;
    fn is_configured(&self) -> bool;
    async fn fetch_signal(&self, keyword: &str) -> Result<Option<ExternalSignal>, AppError>;
}

/// Hardened HTTP client factory (explicit timeout, TLS via rustls, no redirects abuse).
fn build_hardened_client() -> Result<reqwest::Client, AppError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .connect_timeout(Duration::from_secs(3))
        .redirect(reqwest::redirect::Policy::limited(2))
        .user_agent("NicheRadar/1.0 (+https://nicheradar.example)")
        .build()
        .map_err(|err| AppError::internal(format!("failed to initialize http client: {err}")))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GenericSignalResponse {
    interest_index: u8,
    mentions_30d: u32,
}

/// Generic HTTPS API connector used by Google Trends, Reddit, Product Hunt, and G2 adapters.
pub struct ApiSignalConnector {
    source: &'static str,
    endpoint: &'static str,
    api_token: Option<SecretString>,
    client: reqwest::Client,
}

impl ApiSignalConnector {
    pub fn new(
        source: &'static str,
        endpoint: &'static str,
        api_token: Option<SecretString>,
    ) -> Result<Self, AppError> {
        Ok(Self {
            source,
            endpoint,
            api_token,
            client: build_hardened_client()?,
        })
    }
}

#[async_trait]
impl MarketConnector for ApiSignalConnector {
    fn source_name(&self) -> &'static str {
        self.source
    }

    fn is_configured(&self) -> bool {
        self.api_token.is_some()
    }

    async fn fetch_signal(&self, keyword: &str) -> Result<Option<ExternalSignal>, AppError> {
        let Some(token) = &self.api_token else {
            return Ok(None);
        };

        let response = self
            .client
            .get(self.endpoint)
            .bearer_auth(token.expose_secret())
            .query(&[("q", keyword)])
            .send()
            .await
            .map_err(|err| {
                tracing::warn!(source = self.source, error = %err, "connector request failed");
                AppError::internal("upstream connector unavailable")
            })?;

        if !response.status().is_success() {
            tracing::warn!(
                source = self.source,
                status = %response.status(),
                "connector returned non-2xx status"
            );
            return Ok(None);
        }

        let payload: GenericSignalResponse = response.json().await.map_err(|err| {
            tracing::warn!(source = self.source, error = %err, "connector schema validation failed");
            AppError::Validation("Invalid external connector response schema.".to_owned())
        })?;

        let signal = ExternalSignal {
            source: self.source.to_owned(),
            keyword: keyword.to_owned(),
            interest_index: payload.interest_index.min(100),
            mentions_30d: payload.mentions_30d,
        };
        signal.validate()?;
        Ok(Some(signal))
    }
}

/// Registry of all 4 modular market intelligence connectors.
pub struct ConnectorRegistry {
    connectors: Vec<Box<dyn MarketConnector>>,
}

impl ConnectorRegistry {
    pub fn from_config(config: &AppConfig) -> Result<Self, AppError> {
        let connectors: Vec<Box<dyn MarketConnector>> = vec![
            Box::new(ApiSignalConnector::new(
                "google_trends",
                "https://trends.googleapis.com/v1/signals",
                config.google_trends_api_key.clone(),
            )?),
            Box::new(ApiSignalConnector::new(
                "reddit",
                "https://oauth.reddit.com/api/v1/niche_mentions",
                config.reddit_client_token.clone(),
            )?),
            Box::new(ApiSignalConnector::new(
                "product_hunt",
                "https://api.producthunt.com/v2/api/graphql",
                config.product_hunt_api_token.clone(),
            )?),
            Box::new(ApiSignalConnector::new(
                "g2",
                "https://data.g2.com/api/v1/products",
                config.g2_api_token.clone(),
            )?),
        ];

        Ok(Self { connectors })
    }

    pub fn configured_sources(&self) -> Vec<&'static str> {
        self.connectors
            .iter()
            .filter(|c| c.is_configured())
            .map(|c| c.source_name())
            .collect()
    }
}
