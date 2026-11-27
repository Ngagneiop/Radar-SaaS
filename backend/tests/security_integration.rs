#![forbid(unsafe_code)]
#![allow(clippy::similar_names, clippy::too_many_lines)]

use std::path::Path;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::routing::get;
use axum::Router;
use http_body_util::BodyExt;
use nicheradar_backend::auth::jwt::verify_token;
use nicheradar_backend::config::AppConfig;
use nicheradar_backend::db::seed::{DEMO_USER_EMAIL, DEMO_USER_PASSWORD};
use nicheradar_backend::middleware::security::catch_panic_layer;
use nicheradar_backend::security::{contains_trojan_unicode, EccKeyPair};
use nicheradar_backend::{create_app, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn setup_app() -> (Router, AppState) {
    let config = AppConfig::for_testing();
    let state = AppState::for_testing(config)
        .await
        .unwrap_or_else(|err| panic!("failed to init test state: {err}"));
    let app = create_app(&state);
    (app, state)
}

async fn login_as_demo(app: &Router, ip: &str) -> String {
    let payload = json!({
        "email": DEMO_USER_EMAIL,
        "password": DEMO_USER_PASSWORD,
    });
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", ip)
        .body(Body::from(payload.to_string()))
        .unwrap_or_else(|e| panic!("request build failed: {e}"));

    let res = app
        .clone()
        .oneshot(req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(res.status(), StatusCode::OK);

    let bytes = res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("body collect failed: {e}"))
        .to_bytes();
    let json: Value =
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("invalid json: {e}"));
    assert_eq!(json["algorithm"].as_str(), Some("ES256"));
    json["access_token"]
        .as_str()
        .unwrap_or_else(|| panic!("missing access_token"))
        .to_owned()
}

#[tokio::test]
async fn rejects_unknown_json_fields_with_422() {
    let (app, _) = setup_app().await;

    let malicious_payload = json!({
        "email": DEMO_USER_EMAIL,
        "password": DEMO_USER_PASSWORD,
        "is_admin": true
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "10.0.0.1")
        .body(Body::from(malicious_payload.to_string()))
        .unwrap_or_else(|e| panic!("req build failed: {e}"));

    let res = app
        .oneshot(req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn enforces_auth_rate_limiting_with_429_and_retry_after() {
    let (app, _) = setup_app().await;

    for attempt in 1..=6 {
        let payload = json!({
            "email": format!("nobody{attempt}@example.com"),
            "password": "wrong-password-123"
        });
        let req = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "198.51.100.42")
            .body(Body::from(payload.to_string()))
            .unwrap_or_else(|e| panic!("req build failed: {e}"));

        let res = app
            .clone()
            .oneshot(req)
            .await
            .unwrap_or_else(|e| panic!("oneshot failed: {e}"));

        if attempt <= 5 {
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        } else {
            assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
            assert!(
                res.headers().contains_key(header::RETRY_AFTER),
                "429 response must include Retry-After header"
            );
        }
    }
}

#[tokio::test]
async fn enforces_account_lockout_even_across_rotating_ips() {
    let (app, _) = setup_app().await;

    // Simulate distributed credential stuffing against a single email from 6 distinct IPs.
    for attempt in 1..=6 {
        let payload = json!({
            "email": "victim@example.com",
            "password": "wrong-password-123"
        });
        let req = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", format!("203.0.113.{attempt}"))
            .body(Body::from(payload.to_string()))
            .unwrap_or_else(|e| panic!("req build failed: {e}"));

        let res = app
            .clone()
            .oneshot(req)
            .await
            .unwrap_or_else(|e| panic!("oneshot failed: {e}"));

        if attempt <= 5 {
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        } else {
            assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
            assert!(res.headers().contains_key(header::RETRY_AFTER));
        }
    }
}

#[tokio::test]
async fn blocks_unauthenticated_401_and_cross_org_idor_403() {
    let (app, _) = setup_app().await;

    let unauth_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/niches")
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let unauth_res = app
        .clone()
        .oneshot(unauth_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(unauth_res.status(), StatusCode::UNAUTHORIZED);

    let token_a = login_as_demo(&app, "10.0.1.1").await;
    let list_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/niches?horizon=90d")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let list_res = app
        .clone()
        .oneshot(list_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(list_res.status(), StatusCode::OK);
    let list_bytes = list_res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("collect failed: {e}"))
        .to_bytes();
    let niches: Value =
        serde_json::from_slice(&list_bytes).unwrap_or_else(|e| panic!("json failed: {e}"));
    let org_a_niche_id = niches[0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("missing niche id"))
        .to_owned();

    let reg_payload = json!({
        "email": "attacker@other-org.io",
        "password": "SuperSecurePassword123!",
        "full_name": "Other Org User",
        "organization_name": "Other Org"
    });
    let reg_req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "10.0.1.2")
        .body(Body::from(reg_payload.to_string()))
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let reg_res = app
        .clone()
        .oneshot(reg_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(reg_res.status(), StatusCode::CREATED);
    let reg_bytes = reg_res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("collect failed: {e}"))
        .to_bytes();
    let reg_json: Value =
        serde_json::from_slice(&reg_bytes).unwrap_or_else(|e| panic!("json failed: {e}"));
    let token_b = reg_json["access_token"]
        .as_str()
        .unwrap_or_else(|| panic!("missing token_b"))
        .to_owned();

    let idor_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/niches/{org_a_niche_id}"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let idor_res = app
        .clone()
        .oneshot(idor_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(idor_res.status(), StatusCode::FORBIDDEN);

    let idor_pdf_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/niches/{org_a_niche_id}/report.pdf"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let idor_pdf_res = app
        .oneshot(idor_pdf_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(idor_pdf_res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn ecc_p256_jwt_rejects_alg_none_hs256_confusion_and_wrong_key() {
    let (app, state) = setup_app().await;
    let valid_token = login_as_demo(&app, "10.0.3.1").await;

    // 1. Valid ES256 token verifies cleanly with server ECC public key
    assert!(verify_token(&valid_token, &state.ecc_keys).is_ok());

    // 2. Rejects token signed with a different ECC P-256 keypair
    let rogue_ecc = EccKeyPair::generate().unwrap_or_else(|e| panic!("keygen failed: {e}"));
    assert!(verify_token(&valid_token, &rogue_ecc).is_err());

    // 3. Rejects alg:none forged JWT
    let alg_none_token = "eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.eyJzdWIiOiIwMDAwMDAwMC0wMDAwLTAwMDAtMDAwMC0wMDAwMDAwMDAwMDAiLCJvcmdfaWQiOiIwMDAwMDAwMC0wMDAwLTAwMDAtMDAwMC0wMDAwMDAwMDAwMDAiLCJyb2xlIjoib3duZXIiLCJpYXQiOjEsImV4cCI6OTk5OTk5OTk5OX0.";
    assert!(verify_token(alg_none_token, &state.ecc_keys).is_err());

    // 4. Rejects HS256 algorithm confusion attack (signing with the ECC public key PEM as HMAC secret)
    let hs256_forged = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256),
        &json!({
            "sub": uuid::Uuid::new_v4(),
            "org_id": uuid::Uuid::new_v4(),
            "role": "owner",
            "iat": 1,
            "exp": 9_999_999_999_usize
        }),
        &jsonwebtoken::EncodingKey::from_secret(state.ecc_keys.public_pem().as_bytes()),
    )
    .unwrap_or_else(|e| panic!("hs256 encode failed: {e}"));
    assert!(verify_token(&hs256_forged, &state.ecc_keys).is_err());
}

#[tokio::test]
async fn generates_ecc_signed_pdf_with_hardened_headers_and_tamper_detection() {
    let (app, state) = setup_app().await;
    let token = login_as_demo(&app, "10.0.2.1").await;

    let list_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/niches?horizon=365d")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let list_res = app
        .clone()
        .oneshot(list_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));

    assert_eq!(list_res.status(), StatusCode::OK);
    // Verify next-level HTTP security headers
    assert_eq!(
        list_res
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        list_res
            .headers()
            .get(header::X_FRAME_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("DENY")
    );
    assert_eq!(
        list_res
            .headers()
            .get(header::REFERRER_POLICY)
            .and_then(|v| v.to_str().ok()),
        Some("no-referrer")
    );
    assert!(list_res
        .headers()
        .contains_key(header::CONTENT_SECURITY_POLICY));
    assert!(list_res.headers().contains_key("strict-transport-security"));
    assert!(list_res.headers().contains_key("permissions-policy"));
    assert_eq!(
        list_res
            .headers()
            .get("cross-origin-opener-policy")
            .and_then(|v| v.to_str().ok()),
        Some("same-origin")
    );
    assert_eq!(
        list_res
            .headers()
            .get("cross-origin-resource-policy")
            .and_then(|v| v.to_str().ok()),
        Some("same-site")
    );
    assert!(list_res.headers().contains_key("x-request-id"));

    let list_bytes = list_res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("collect failed: {e}"))
        .to_bytes();
    let niches: Value =
        serde_json::from_slice(&list_bytes).unwrap_or_else(|e| panic!("json failed: {e}"));
    let arr = niches
        .as_array()
        .unwrap_or_else(|| panic!("expected array"));
    assert!(arr.len() >= 12);
    let niche_id = arr[0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("missing id"))
        .to_owned();

    // Download ECC-signed PDF report
    let pdf_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/niches/{niche_id}/report.pdf?horizon=180d"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("x-forwarded-for", "10.0.2.1")
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let pdf_res = app
        .oneshot(pdf_req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));

    assert_eq!(pdf_res.status(), StatusCode::OK);
    assert_eq!(
        pdf_res
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    let ecc_sig = pdf_res
        .headers()
        .get("x-report-signature-ecc")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_else(|| panic!("missing x-report-signature-ecc"))
        .to_owned();
    assert!(pdf_res.headers().contains_key("x-report-sha256"));
    assert!(pdf_res.headers().contains_key("x-report-key-fingerprint"));

    let pdf_bytes = pdf_res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("collect failed: {e}"))
        .to_bytes();
    assert!(pdf_bytes.starts_with(b"%PDF-"));
    assert!(
        state.ecc_keys.verify_bytes(&pdf_bytes, &ecc_sig),
        "PDF ECC P-256 signature must verify against server public key"
    );

    // Tamper 1 byte -> ECC signature verification MUST fail
    let mut tampered = pdf_bytes.to_vec();
    if let Some(last) = tampered.last_mut() {
        *last ^= 0xFF;
    }
    assert!(
        !state.ecc_keys.verify_bytes(&tampered, &ecc_sig),
        "Tampered PDF must fail ECC P-256 verification"
    );
}

#[tokio::test]
async fn rejects_trojan_source_bidi_payloads_with_422() {
    let (app, _) = setup_app().await;
    let token = login_as_demo(&app, "10.0.4.1").await;

    // Payload containing Unicode Right-to-Left Override (U+202E, CVE-2021-42574 Trojan Source)
    let trojan_payload = json!({
        "name": "Safe Niche \u{202E}txt.exe",
        "category": "FinTech",
        "tagline": "Legitimate looking tagline with hidden trojan bidi",
        "description": "Description longer than twenty characters for validation.",
        "target_persona": "SaaS Founders",
        "competition_weakness_score": 80,
        "willingness_to_pay_score": 80,
        "retention_score": 80
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/niches")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(trojan_payload.to_string()))
        .unwrap_or_else(|e| panic!("req build failed: {e}"));

    let res = app
        .oneshot(req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[test]
fn repository_contains_zero_trojan_source_bidirectional_characters() {
    fn scan_dir(dir: &Path, violations: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if matches!(
                name_str.as_ref(),
                "target" | "node_modules" | ".next" | "dist" | ".git"
            ) {
                continue;
            }
            if path.is_dir() {
                scan_dir(&path, violations);
            } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(
                    ext,
                    "rs" | "ts" | "tsx" | "js" | "json" | "yml" | "yaml" | "sql" | "toml"
                ) {
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if contains_trojan_unicode(&content) {
                            violations.push(path.display().to_string());
                        }
                    }
                }
            }
        }
    }

    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap_or(manifest_dir);
    let mut violations = Vec::new();

    for sub in [
        "backend/src",
        "backend/migrations",
        "src",
        "frontend/src",
        ".github",
    ] {
        scan_dir(&repo_root.join(sub), &mut violations);
    }

    assert!(
        violations.is_empty(),
        "Trojan Source / hidden bidi characters detected in files: {violations:?}"
    );
}

#[tokio::test]
async fn catch_panic_layer_sanitizes_500_without_leaking_internal_details() {
    let secret_panic_msg = "SUPER_SECRET_DB_PASSWORD_LEAK_TEST";
    let app = Router::new()
        .route(
            "/panic",
            get(move || async move {
                panic!("{secret_panic_msg}");
            }),
        )
        .layer(catch_panic_layer());

    let req = Request::builder()
        .method(Method::GET)
        .uri("/panic")
        .body(Body::empty())
        .unwrap_or_else(|e| panic!("req build failed: {e}"));
    let res = app
        .oneshot(req)
        .await
        .unwrap_or_else(|e| panic!("oneshot failed: {e}"));

    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body_bytes = res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("collect failed: {e}"))
        .to_bytes();
    let body_text = String::from_utf8_lossy(&body_bytes);
    assert!(
        !body_text.contains(secret_panic_msg),
        "500 response must NEVER leak panic message or stacktrace"
    );
    assert!(body_text.contains("INTERNAL_ERROR"));
}
