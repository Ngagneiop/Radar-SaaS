use chrono::Utc;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::types::{OrgId, UserId, UserRole};
use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: Uuid,
    pub org_id: Uuid,
    pub role: UserRole,
    pub iat: usize,
    pub exp: usize,
}

/// Issues a signed HS256 JWT scoped to a user, organization, and role.
pub fn issue_token(
    user_id: UserId,
    org_id: OrgId,
    role: UserRole,
    secret: &SecretString,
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

    let header = Header::new(Algorithm::HS256);
    encode(
        &header,
        &claims,
        &EncodingKey::from_secret(secret.expose_secret().as_bytes()),
    )
    .map_err(|err| AppError::internal(format!("jwt signing failed: {err}")))
}

/// Validates and decodes an HS256 JWT.
pub fn verify_token(token: &str, secret: &SecretString) -> Result<TokenClaims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    validation.leeway = 5;

    decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(secret.expose_secret().as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized)
}
