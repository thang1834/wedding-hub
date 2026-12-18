//! Integration tests for slice A (auth + organizations + taxonomy) through
//! the real router with an in-memory store/cache.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use chrono::{Duration, Utc};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;
use wedding_hub_backend::auth::hash_token;
use wedding_hub_backend::cache::memory_cache;
use wedding_hub_backend::config::AppConfig;
use wedding_hub_backend::models::OneTimeToken;
use wedding_hub_backend::store::{MemoryStore, SharedStore};
use wedding_hub_backend::{build_app, AppState};

fn test_app() -> (Router, SharedStore) {
    test_app_with_config(AppConfig::for_tests())
}

fn test_app_with_config(config: AppConfig) -> (Router, SharedStore) {
    let store: SharedStore = Arc::new(MemoryStore::new());
    let state = AppState {
        config: Arc::new(config),
        store: Arc::clone(&store),
        cache: memory_cache(),
    };
    (build_app(state), store)
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let request = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request builds"),
        None => builder.body(Body::empty()).expect("request builds"),
    };
    let response = app.clone().oneshot(request).await.expect("app responds");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body reads");
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

async fn register(app: &Router, email: &str) -> Value {
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": "Matkhau123",
            "displayName": "Người Dùng Thử",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register: {body}");
    body["data"].clone()
}

#[tokio::test]
async fn health_and_ready_report_store_and_cache() {
    let (app, _) = test_app();
    let (status, body) = call(&app, "GET", "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "ok");
    assert!(body["meta"]["requestId"].is_string());

    for uri in ["/ready", "/api/v1/health"] {
        let (status, body) = call(&app, "GET", uri, None, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(body["data"]["status"], "ok");
        assert_eq!(body["data"]["store"], "memory");
        assert_eq!(body["data"]["cache"], "memory");
    }

    let (status, body) = call(&app, "GET", "/api/v1/khong-ton-tai", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn register_login_and_me_flow() {
    let (app, _) = test_app();
    let data = register(&app, "chu-studio@example.com").await;
    assert_eq!(data["user"]["email"], "chu-studio@example.com");
    assert!(data["user"].get("passwordHash").is_none());
    let access = data["accessToken"]
        .as_str()
        .expect("access token")
        .to_owned();

    let (status, body) = call(&app, "GET", "/api/v1/me", Some(&access), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["user"]["displayName"], "Người Dùng Thử");
    assert_eq!(
        body["data"]["memberships"].as_array().map(Vec::len),
        Some(0)
    );

    // Wrong password and unknown identifier share the generic error.
    for (identifier, password) in [
        ("chu-studio@example.com", "SaiMatKhau1"),
        ("khong-co@example.com", "Matkhau123"),
    ] {
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/auth/login",
            None,
            Some(json!({ "identifier": identifier, "password": password })),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
    }

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({
            "identifier": "chu-studio@example.com",
            "password": "Matkhau123",
            "deviceLabel": "Máy tính quầy",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let access = body["data"]["accessToken"]
        .as_str()
        .expect("access token")
        .to_owned();

    let (status, body) = call(&app, "GET", "/api/v1/me/sessions", Some(&access), None).await;
    assert_eq!(status, StatusCode::OK);
    let sessions = body["data"]["sessions"].as_array().expect("sessions list");
    assert_eq!(sessions.len(), 2, "register + login sessions: {body}");
    assert!(sessions.iter().any(|s| s["deviceLabel"] == "Máy tính quầy"));

    let (status, body) = call(&app, "GET", "/api/v1/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHENTICATED");
}

#[tokio::test]
async fn register_validation_rejects_weak_password_and_bad_phone() {
    let (app, _) = test_app();
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": "yeu@example.com",
            "password": "abcdefgh",
            "displayName": "Yếu",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "PASSWORD_WEAK");

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "phone": "12345",
            "password": "Matkhau123",
            "displayName": "Sai Số",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "VALIDATION_FAILED");
}

#[tokio::test]
async fn refresh_rotation_and_reuse_revokes_all_sessions() {
    let (app, _) = test_app();
    let data = register(&app, "xoay-token@example.com").await;
    let first_refresh = data["refreshToken"].as_str().expect("refresh").to_owned();

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refreshToken": first_refresh })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let second_refresh = body["data"]["refreshToken"]
        .as_str()
        .expect("rotated refresh")
        .to_owned();
    assert_ne!(first_refresh, second_refresh);

    // Presenting the rotated-out token again = reuse -> everything revoked.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refreshToken": first_refresh })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "REFRESH_TOKEN_REUSED");

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refreshToken": second_refresh })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "new token also revoked: {body}"
    );
}

async fn seed_one_time_token(store: &SharedStore, user_id: Uuid, purpose: &str, plain: &str) {
    store
        .create_one_time_token(OneTimeToken {
            id: Uuid::new_v4(),
            user_id,
            purpose: purpose.to_owned(),
            token_hash: hash_token(plain),
            expires_at: Utc::now() + Duration::hours(1),
            used_at: None,
            created_at: Utc::now(),
        })
        .await
        .expect("seed token");
}

#[tokio::test]
async fn verify_email_and_password_reset_via_one_time_tokens() {
    let (app, store) = test_app();
    let data = register(&app, "xac-minh@example.com").await;
    let user_id: Uuid = data["user"]["id"]
        .as_str()
        .expect("user id")
        .parse()
        .expect("uuid");
    let old_refresh = data["refreshToken"].as_str().expect("refresh").to_owned();

    seed_one_time_token(&store, user_id, "email_verify", "verify-plain-token").await;
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/verify-email",
        None,
        Some(json!({ "token": "verify-plain-token" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["data"]["user"]["emailVerifiedAt"].is_string());

    // Single-use: the same token cannot be replayed.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/verify-email",
        None,
        Some(json!({ "token": "verify-plain-token" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "TOKEN_INVALID");

    // Forgot-password answers generically for unknown accounts too.
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/auth/forgot-password",
        None,
        Some(json!({ "identifier": "khong-co@example.com" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    seed_one_time_token(&store, user_id, "password_reset", "reset-plain-token").await;
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/auth/reset-password",
        None,
        Some(json!({ "token": "reset-plain-token", "newPassword": "MatKhauMoi456" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Old refresh token revoked by the reset; old password no longer works.
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/auth/refresh",
        None,
        Some(json!({ "refreshToken": old_refresh })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "xac-minh@example.com", "password": "Matkhau123" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/auth/login",
        None,
        Some(json!({ "identifier": "xac-minh@example.com", "password": "MatKhauMoi456" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn organization_invite_and_cross_tenant_denial() {
    let (app, _) = test_app();
    let owner_a = register(&app, "chu-a@example.com").await;
    let token_a = owner_a["accessToken"].as_str().expect("token a").to_owned();
    let member = register(&app, "nhan-vien@example.com").await;
    let outsider = register(&app, "chu-b@example.com").await;
    let token_b = outsider["accessToken"]
        .as_str()
        .expect("token b")
        .to_owned();

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/organizations",
        Some(&token_a),
        Some(json!({ "name": "Studio Ánh Dương", "kind": "studio", "branchName": "Cơ sở 1" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let org_a = body["data"]["organization"]["id"]
        .as_str()
        .expect("org id")
        .to_owned();
    let branch_a = body["data"]["branch"]["id"]
        .as_str()
        .expect("branch id")
        .to_owned();
    assert_eq!(body["data"]["membership"]["role"], "VENDOR_OWNER");
    assert_eq!(body["data"]["branch"]["isPrimary"], true);

    // Invite the second user as staff; inviting a stranger 404s with guidance.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/members/invite"),
        Some(&token_a),
        Some(json!({ "email": "nhan-vien@example.com", "role": "VENDOR_STAFF" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["membership"]["userId"], member["user"]["id"]);

    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/members/invite"),
        Some(&token_a),
        Some(json!({ "email": "chua-co@example.com", "role": "VENDOR_STAFF" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/organizations/{org_a}/members"),
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let members = body["data"]["members"].as_array().expect("members");
    assert_eq!(members.len(), 2);
    assert!(members
        .iter()
        .any(|m| m["email"] == "nhan-vien@example.com" && m["role"] == "VENDOR_STAFF"));

    // Outsider (owner of their own org B) cannot read org A.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/organizations",
        Some(&token_b),
        Some(json!({ "name": "Studio B", "kind": "studio" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let org_b = body["data"]["organization"]["id"]
        .as_str()
        .expect("org b id")
        .to_owned();

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/organizations/{org_a}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "NOT_A_MEMBER");

    // Patching org A's branch through org B's path is a tenant-filtered 404.
    let (status, body) = call(
        &app,
        "PATCH",
        &format!("/api/v1/organizations/{org_b}/branches/{branch_a}"),
        Some(&token_b),
        Some(json!({ "name": "Chi nhánh bị chiếm" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "NOT_FOUND");

    // The last owner cannot be demoted or removed.
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/organizations/{org_a}/members"),
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let owner_membership = body["data"]["members"]
        .as_array()
        .expect("members")
        .iter()
        .find(|m| m["role"] == "VENDOR_OWNER")
        .expect("owner membership")["id"]
        .as_str()
        .expect("membership id")
        .to_owned();
    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/api/v1/organizations/{org_a}/members/{owner_membership}"),
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "LAST_OWNER");
}

#[tokio::test]
async fn public_taxonomy_lists_are_seeded() {
    let (app, _) = test_app();
    let (status, body) = call(&app, "GET", "/api/v1/service-categories", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let codes: Vec<&str> = body["data"]["serviceCategories"]
        .as_array()
        .expect("categories")
        .iter()
        .filter_map(|c| c["code"].as_str())
        .collect();
    for expected in ["studio", "trap-le-vat", "wedding-car"] {
        assert!(codes.contains(&expected), "missing {expected}: {codes:?}");
    }

    let (status, body) = call(&app, "GET", "/api/v1/provinces", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(
        body["data"]["provinces"]
            .as_array()
            .expect("provinces")
            .len(),
        0
    );

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/provinces/ha-noi/districts",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(
        body["data"]["districts"]
            .as_array()
            .expect("districts")
            .len(),
        0
    );

    let (status, body) = call(&app, "GET", "/api/v1/checklist-templates", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(
        body["data"]["checklistTemplates"]
            .as_array()
            .expect("templates")
            .len(),
        0
    );
}

#[tokio::test]
async fn auth_rate_limit_kicks_in() {
    let mut config = AppConfig::for_tests();
    config.rate_limit_auth_per_minute = 2;
    let (app, _) = test_app_with_config(config);
    let mut last_status = StatusCode::OK;
    let mut last_body = Value::Null;
    for _ in 0..3 {
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/auth/login",
            None,
            Some(json!({ "identifier": "spam@example.com", "password": "Matkhau123" })),
        )
        .await;
        last_status = status;
        last_body = body;
    }
    assert_eq!(last_status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(last_body["error"]["code"], "RATE_LIMITED");
}

/// Migration + PostgreSQL store smoke test. Runs only when `DATABASE_URL` is
/// set (CI provides a postgres:16 service); skipped locally without one.
#[tokio::test]
async fn postgres_migrations_and_taxonomy_seed() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        return;
    };
    let mut config = AppConfig::for_tests();
    config.database_url = Some(database_url);
    let store = wedding_hub_backend::pg::connect_and_migrate(&config)
        .await
        .expect("connect and migrate");
    assert_eq!(store.kind(), "postgres");
    let categories = store.service_categories().await.expect("categories");
    assert!(
        categories.iter().any(|c| c.code == "studio"),
        "taxonomy seed present"
    );
    let provinces = store.provinces().await.expect("provinces");
    assert!(!provinces.is_empty(), "province seed present");
}
