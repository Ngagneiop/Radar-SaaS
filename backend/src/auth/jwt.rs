use chrono::Utc;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::types::{OrgId, UserId, UserRole};
use crate::error::AppError;
use crate::security::EccKeyPair;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: Uuid,
    pub org_id: Uuid,
    pub role: UserRole,
    pub iat: usize,
    pub exp: usize,
}

/// Issues an asymmetric ECDSA P-256 (`ES256`) signed JWT scoped to a user, organization, and role.
pub fn issue_token(
    user_id: UserId,
    org_id: OrgId,
    role: UserRole,
    ecc_keys: &EccKeyPair,
    expiration_secs: u64,
) -> Result<String, AppError> {
    let now = Utc::now().timestamp();
    let iat = usize::try_from(now).unwrap_or(0);
    let exp = iat.saturating_add(usize::try_from(expiration_secs).unwrap_or(3600));

    let claims = TokenClaims {
        sub: user_id.into_inner(),
        org_id: org_id.into_inner(),
        role,
        iat,
        exp,
    };

    let header = Header::new(Algorithm::ES256);
    let encoding_key = EncodingKey::from_ec_pem(ecc_keys.private_pem().expose_secret().as_bytes())
        .map_err(|err| AppError::internal(format!("ecc jwt encoding key error: {err}")))?;

    encode(&header, &claims, &encoding_key)
        .map_err(|err| AppError::internal(format!("ecc jwt signing failed: {err}")))
}

/// Validates and decodes an asymmetric `ES256` JWT using the ECC P-256 public key.
/// Strictly pins `Algorithm::ES256` so `alg: none` and `HS256` algorithm-confusion attacks are rejected.
pub fn verify_token(token: &str, ecc_keys: &EccKeyPair) -> Result<TokenClaims, AppError> {
    let mut validation = Validation::new(Algorithm::ES256);
    validation.validate_exp = true;
    validation.leeway = 5;

    let decoding_key = DecodingKey::from_ec_pem(ecc_keys.public_pem().as_bytes())
        .map_err(|err| AppError::internal(format!("ecc jwt decoding key error: {err}")))?;

    decode::<TokenClaims>(token, &decoding_key, &validation)
        .map(|data| data.claims)
        .map_err(|_| AppError::Unauthorized)
}
