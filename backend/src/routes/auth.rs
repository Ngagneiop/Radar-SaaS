use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::Serialize;
use validator::Validate;

use crate::auth::extractor::{build_session_cookie, clear_session_cookie, AuthUser};
use crate::auth::jwt::issue_token;
use crate::auth::password::{hash_password, verify_password};
use crate::db::seed::seed_niches_for_org;
use crate::domain::models::{Organization, PublicUser, User};
use crate::domain::types::{LoginRequest, OrgId, RegisterRequest, UserId, UserRole};
use crate::error::AppError;
use crate::security::reject_trojan_text;
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub algorithm: &'static str,
    pub expires_in: u64,
    pub user: PublicUser,
}

pub async fn register(
    State(state): State<AppState>,
    payload: Result<Json<RegisterRequest>, JsonRejection>,
) -> Result<Response, AppError> {
    let Json(req) = payload?;
    req.validate()?;
    reject_trojan_text("email", &req.email)?;
    reject_trojan_text("full_name", &req.full_name)?;
    reject_trojan_text("organization_name", &req.organization_name)?;

    let email = req.email.trim().to_lowercase();
    if state.repo.find_user_by_email(&email).await?.is_some() {
        return Err(AppError::Conflict(
            "Email is already registered.".to_owned(),
        ));
    }

    let org_id = OrgId::new();
    let org = Organization {
        id: org_id,
        name: req.organization_name.trim().to_owned(),
        plan: "pro".to_owned(),
        created_at: Utc::now(),
    };
    state.repo.create_organization(org).await?;

    let password_hash = hash_password(&req.password)?;
    let user = User {
        id: UserId::new(),
        org_id,
        email,
        full_name: req.full_name.trim().to_owned(),
        password_hash,
        role: UserRole::Owner,
        created_at: Utc::now(),
    };
    let created = state.repo.create_user(user).await?;

    seed_niches_for_org(state.repo.as_ref(), org_id).await?;

    let token = issue_token(
        created.id,
        created.org_id,
        created.role,
        &state.ecc_keys,
        state.config.jwt_expiration_secs,
    )?;

    let body = AuthResponse {
        access_token: token.clone(),
        token_type: "Bearer",
        algorithm: "ES256",
        expires_in: state.config.jwt_expiration_secs,
        user: PublicUser::from(&created),
    };

    let mut response = (StatusCode::CREATED, Json(body)).into_response();
    let cookie = build_session_cookie(
        &token,
        state.config.jwt_expiration_secs,
        state.config.cookie_secure,
    );
    if let Ok(header_val) = HeaderValue::from_str(&cookie) {
        response
            .headers_mut()
            .insert(header::SET_COOKIE, header_val);
    }
    Ok(response)
}

pub async fn login(
    State(state): State<AppState>,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Response, AppError> {
    let Json(req) = payload?;
    req.validate()?;
    reject_trojan_text("email", &req.email)?;

    let email = req.email.trim().to_lowercase();
    if let Err(retry_after_secs) = state.account_lockout.check_locked(&email) {
        return Err(AppError::RateLimited { retry_after_secs });
    }

    let Some(user) = state.repo.find_user_by_email(&email).await? else {
        state.account_lockout.record_failure(&email);
        return Err(AppError::Unauthorized);
    };

    if !verify_password(&req.password, &user.password_hash) {
        state.account_lockout.record_failure(&email);
        return Err(AppError::Unauthorized);
    }

    state.account_lockout.record_success(&email);

    let token = issue_token(
        user.id,
        user.org_id,
        user.role,
        &state.ecc_keys,
        state.config.jwt_expiration_secs,
    )?;

    let body = AuthResponse {
        access_token: token.clone(),
        token_type: "Bearer",
        algorithm: "ES256",
        expires_in: state.config.jwt_expiration_secs,
        user: PublicUser::from(&user),
    };

    let mut response = (StatusCode::OK, Json(body)).into_response();
    let cookie = build_session_cookie(
        &token,
        state.config.jwt_expiration_secs,
        state.config.cookie_secure,
    );
    if let Ok(header_val) = HeaderValue::from_str(&cookie) {
        response
            .headers_mut()
            .insert(header::SET_COOKIE, header_val);
    }
    Ok(response)
}

pub async fn logout(State(state): State<AppState>) -> Response {
    let mut response = StatusCode::NO_CONTENT.into_response();
    let cookie = clear_session_cookie(state.config.cookie_secure);
    if let Ok(header_val) = HeaderValue::from_str(&cookie) {
        response
            .headers_mut()
            .insert(header::SET_COOKIE, header_val);
    }
    response
}

pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<PublicUser>, AppError> {
    let user = state
        .repo
        .find_user_by_id(auth.user_id)
        .await?
        .ok_or(AppError::Unauthorized)?;
    Ok(Json(PublicUser::from(&user)))
}
