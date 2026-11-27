use axum::extract::State;
use axum::Json;
use serde::Serialize;

use crate::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub jwt_algorithm: &'static str,
    pub configured_connectors: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct PublicKeyResponse {
    pub algorithm: &'static str,
    pub curve: &'static str,
    pub fingerprint: String,
    pub public_key_pem: String,
}

pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "nicheradar-backend",
        jwt_algorithm: "ES256",
        configured_connectors: state.connectors.configured_sources(),
    })
}

/// Exposes the server's ECDSA P-256 public key so clients can verify `ES256` JWTs
/// and cryptographic PDF report signatures (`X-Report-Signature-ECC`).
pub async fn security_public_key(State(state): State<AppState>) -> Json<PublicKeyResponse> {
    Json(PublicKeyResponse {
        algorithm: "ES256 / ECDSA-P256-SHA256",
        curve: "NIST P-256 (secp256r1)",
        fingerprint: state.ecc_keys.fingerprint().to_owned(),
        public_key_pem: state.ecc_keys.public_pem().to_owned(),
    })
}
