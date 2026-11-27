#![forbid(unsafe_code)]
#![allow(clippy::similar_names, clippy::too_many_lines)]

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::routing::get;
use axum::Router;
use http_body_util::BodyExt;
use nicheradar_backend::config::AppConfig;
use nicheradar_backend::db::seed::{DEMO_USER_EMAIL, DEMO_USER_PASSWORD};
use nicheradar_backend::middleware::security::catch_panic_layer;
use nicheradar_backend::{create_app, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn setup_app() -> Router {
    let config = AppConfig::for_testing();
    let state = AppState::for_testing(config)
        .await
        .unwrap_or_else(|err| panic!("failed to init test state: {err}"));
    create_app(&state)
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
    json["access_token"]
        .as_str()
        .unwrap_or_else(|| panic!("missing access_token"))
        .to_owned()
}

#[tokio::test]
async fn rejects_unknown_json_fields_with_422() {
    let app = setup_app().await;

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
    let app = setup_app().await;

    // Default test limit for Auth tier is 5 req/min per IP.
    for attempt in 1..=6 {
        let payload = json!({
            "email": "nobody@example.com",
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
async fn blocks_unauthenticated_401_and_cross_org_idor_403() {
    let app = setup_app().await;

    // 1. Unauthenticated request -> 401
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

    // 2. Login as Org A (Demo) and fetch a niche ID owned by Org A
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

    // 3. Register Org B user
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

    // 4. Org B attempts to access Org A's niche -> 403 Forbidden (Anti-IDOR)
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

    // 5. Org B attempts to download Org A's PDF report -> 403 Forbidden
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
async fn generates_valid_pdf_with_security_headers_and_dynamic_horizons() {
    let app = setup_app().await;
    let token = login_as_demo(&app, "10.0.2.1").await;

    // Fetch niches on 365d horizon and verify 12 data points + security headers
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
    assert_eq!(
        arr[0]["metrics"]["series"]
            .as_array()
            .unwrap_or_else(|| panic!("missing series"))
            .len(),
        12
    );

    let niche_id = arr[0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("missing id"))
        .to_owned();

    // Download pure-Rust A4 PDF report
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
    assert_eq!(
        pdf_res
            .headers()
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"nicheradar-etude.pdf\"")
    );
    assert_eq!(
        pdf_res
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );

    let pdf_bytes = pdf_res
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|e| panic!("collect failed: {e}"))
        .to_bytes();
    assert!(
        pdf_bytes.starts_with(b"%PDF-"),
        "PDF must start with %PDF- magic header"
    );
    assert!(
        pdf_bytes.len() > 1024,
        "PDF should contain full market study content"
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
