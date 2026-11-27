use axum::async_trait;
use axum::extract::FromRequestParts;
use axum::http::header;
use axum::http::request::Parts;

use crate::auth::jwt::verify_token;
use crate::domain::types::{OrgId, UserId, UserRole};
use crate::error::AppError;
use crate::AppState;

pub const SESSION_COOKIE_NAME: &str = "nicheradar_session";

/// Authenticated principal extracted from a verified Bearer JWT or `HttpOnly` cookie.
/// Every tenant-scoped route uses `org_id` to prevent cross-organization IDOR.
#[derive(Debug, Clone, Copy)]
pub struct AuthUser {
    pub user_id: UserId,
    pub org_id: OrgId,
    pub role: UserRole,
}

impl AuthUser {
    pub fn require_write(&self) -> Result<(), AppError> {
        if self.role.can_write() {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_bearer_token(parts)
            .or_else(|| extract_cookie_token(parts))
            .ok_or(AppError::Unauthorized)?;

        let claims = verify_token(&token, &state.config.jwt_secret)?;
        Ok(Self {
            user_id: UserId(claims.sub),
            org_id: OrgId(claims.org_id),
            role: claims.role,
        })
    }
}

fn extract_bearer_token(parts: &Parts) -> Option<String> {
    let header_val = parts.headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let token = header_val.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_owned())
    }
}

fn extract_cookie_token(parts: &Parts) -> Option<String> {
    let cookie_header = parts.headers.get(header::COOKIE)?.to_str().ok()?;
    for segment in cookie_header.split(';') {
        let trimmed = segment.trim();
        if let Some((name, val)) = trimmed.split_once('=') {
            if name.trim() == SESSION_COOKIE_NAME {
                let value = val.trim();
                if !value.is_empty() {
                    return Some(value.to_owned());
                }
            }
        }
    }
    None
}

/// Builds a hardened `Set-Cookie` header value (`HttpOnly; SameSite=Strict; [Secure]`).
pub fn build_session_cookie(token: &str, max_age_secs: u64, secure: bool) -> String {
    let secure_flag = if secure { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age_secs}{secure_flag}"
    )
}

/// Builds a cookie-clearing `Set-Cookie` header value for logout.
pub fn clear_session_cookie(secure: bool) -> String {
    let secure_flag = if secure { "; Secure" } else { "" };
    format!("{SESSION_COOKIE_NAME}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{secure_flag}")
}
