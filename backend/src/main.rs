#![forbid(unsafe_code)]

use std::net::SocketAddr;

use nicheradar_backend::config::AppConfig;
use nicheradar_backend::{create_app, AppState};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "nicheradar_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let config = AppConfig::from_env()?;
    let addr: SocketAddr = format!("{}:{}", config.server_host, config.server_port).parse()?;
    tracing::info!(
        host = %config.server_host,
        port = config.server_port,
        jwt_secret_len = config.jwt_secret_len(),
        "validated configuration and booting NicheRadar backend"
    );

    let state = AppState::from_config(config).await?;
    let app = create_app(&state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "NicheRadar backend listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
