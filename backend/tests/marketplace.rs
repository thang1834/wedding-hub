//! Integration tests for GĐ2 marketplace (features #35-#52) through the
//! real router with an in-memory store. Demo catalogue rows are seeded
//! (isDemo=true), so assertions filter by unique names/slugs.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use chrono::Utc;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;
use wedding_hub_backend::cache::memory_cache;
use wedding_hub_backend::config::AppConfig;
use wedding_hub_backend::models::BookingCompletion;
use wedding_hub_backend::store::{MemoryStore, SharedStore};
use wedding_hub_backend::{build_app, AppState};

fn test_app() -> (Router, SharedStore) {
    let store: SharedStore = Arc::new(MemoryStore::new());
    let app = build_app(AppState {
        config: Arc::new(AppConfig::for_tests()),
        store: Arc::clone(&store),
        cache: memory_cache(),
    });
    (app, store)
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

/// Returns (access token, user id).
async fn register(app: &Router, email: &str, name: &str) -> (String, String) {
    // Unique phone per test account (derived from the email) so several
    // registrations in one app never collide.
    let phone_suffix: u32 = email.bytes().fold(0_u32, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u32::from(byte))
    }) % 10_000_000;
    let phone = format!("090{phone_suffix:07}");
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "phone": phone,
            "password": "Matkhau123",
            "displayName": name,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register {email}: {body}");
    (
        body["data"]["accessToken"]
            .as_str()
            .expect("access token")
            .to_owned(),
        body["data"]["user"]["id"]
            .as_str()
            .expect("user id")
            .to_owned(),
    )
}

async fn make_admin(app: &Router, store: &SharedStore, email: &str) -> String {
    let (token, _) = register(app, email, "Quản Trị").await;
    let mut user = store
        .user_by_email(email)
        .await
        .expect("store ok")
        .expect("admin user exists");
    user.platform_role = Some("PLATFORM_ADMIN".to_owned());
    store.update_user(&user).await.expect("promote admin");
    token
}

async fn create_project(app: &Router, token: &str) -> String {
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/wedding-projects",
        Some(token),
        Some(json!({
            "title": "Đám cưới thử",
            "groomName": "An",
            "brideName": "Bình",
            "weddingDate": "2027-01-20",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create project: {body}");
    body["data"]["id"].as_str().expect("project id").to_owned()
}

/// Create an organization and take its vendor profile through
/// verification + publish. Returns (owner token, organization id, slug).
async fn make_public_vendor(
    app: &Router,
    admin: &str,
    email: &str,
    spec: (&str, &str, &str, &str, i64),
) -> (String, String, String) {
    let (name, slug, category, province, price_from) = spec;
    let (owner, _) = register(app, email, name).await;
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/organizations",
        Some(&owner),
        Some(json!({ "name": name, "kind": "studio" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create org: {body}");
    let org_id = body["data"]["organization"]["id"]
        .as_str()
        .expect("org id")
        .to_owned();
    let (status, body) = call(
        app,
        "PUT",
        &format!("/api/v1/organizations/{org_id}/vendor-profile"),
        Some(&owner),
        Some(json!({
            "name": name,
            "slug": slug,
            "intro": format!("Giới thiệu {name}"),
            "description": "Mô tả chi tiết",
            "address": "1 Đường Thử",
            "province": province,
            "district": "Cầu Giấy",
            "serviceAreas": [province],
            "categories": [category],
            "styles": ["hàn quốc"],
            "openingHours": "08:00-20:00",
            "cancellationSummary": "Hủy trước 30 ngày hoàn cọc",
            "portfolio": [{ "url": "https://example.com/a.jpg", "caption": "Ảnh mẫu" }],
            "availabilityEnabled": true,
            "unavailableDates": ["2027-01-10"],
            "priceFromVnd": price_from,
            "submitForVerification": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "put profile: {body}");
    assert_eq!(body["data"]["status"], "pending");
    let (status, body) = call(
        app,
        "POST",
        &format!("/api/v1/admin/organizations/{org_id}/verification"),
        Some(admin),
        Some(json!({ "status": "verified", "note": "Đã kiểm tra" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "verify: {body}");
    let (status, body) = call(
        app,
        "POST",
        &format!("/api/v1/organizations/{org_id}/vendor-profile/publish"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "publish: {body}");
    assert_eq!(body["data"]["published"], true);
    (owner, org_id, slug.to_owned())
}

#[tokio::test]
async fn search_filters_pagination_and_unverified_hidden() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-search@example.com").await;
    let (owner, org_id, slug) = make_public_vendor(
        &app,
        &admin,
        "alpha@example.com",
        (
            "Studio Alphaunique",
            "studio-alphaunique",
            "studio",
            "Hà Nội",
            10_000_000,
        ),
    )
    .await;
    // Package price becomes the card priceFrom.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_id}/service-packages"),
        Some(&owner),
        Some(json!({
            "name": "Gói chụp cơ bản",
            "category": "studio",
            "priceFromVnd": 9_000_000,
            "priceToVnd": 15_000_000,
            "unit": "gói",
            "includes": ["Album 30 trang"],
            "excludes": ["Di chuyển xa"],
            "surcharges": [{ "label": "OT", "note": "500k/giờ" }],
            "active": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "package: {body}");
    let package_id = body["data"]["id"].as_str().expect("package id").to_owned();

    // Unverified vendor must stay invisible publicly.
    let (beta_owner, _) = register(&app, "beta@example.com", "Beta").await;
    let (_, body) = call(
        &app,
        "POST",
        "/api/v1/organizations",
        Some(&beta_owner),
        Some(json!({ "name": "Studio Betaunique", "kind": "studio" })),
    )
    .await;
    let beta_org = body["data"]["organization"]["id"]
        .as_str()
        .expect("beta org")
        .to_owned();
    let (status, _) = call(
        &app,
        "PUT",
        &format!("/api/v1/organizations/{beta_org}/vendor-profile"),
        Some(&beta_owner),
        Some(json!({
            "name": "Studio Betaunique",
            "slug": "studio-betaunique",
            "categories": ["studio"],
            "province": "Hà Nội",
            "submitForVerification": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // Publish before verification is a 422.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{beta_org}/vendor-profile/publish"),
        Some(&beta_owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "VENDOR_NOT_VERIFIED");

    let search = |uri: String| {
        let app = app.clone();
        async move { call(&app, "GET", &uri, None, None).await }
    };
    let (_, body) = search(
        "/api/v1/marketplace/vendors?category=studio&province=ha-noi&q=alphaunique".to_owned(),
    )
    .await;
    assert_eq!(body["data"]["total"], 1, "filtered search: {body}");
    let card = &body["data"]["items"][0];
    assert_eq!(card["slug"], slug);
    assert_eq!(card["priceFromVnd"], 9_000_000);
    assert_eq!(card["verified"], true);
    assert_eq!(card["ratingAverage"], 0.0);
    assert_eq!(card["ratingCount"], 0);
    assert_eq!(card["isDemo"], false);

    let (_, body) = search("/api/v1/marketplace/vendors?q=betaunique".to_owned()).await;
    assert_eq!(body["data"]["total"], 0, "unverified hidden: {body}");
    let (status, _) = search("/api/v1/marketplace/vendors/studio-betaunique".to_owned()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Budget, date, style, rating filters.
    let (_, body) =
        search("/api/v1/marketplace/vendors?q=alphaunique&budgetMax=8000000".into()).await;
    assert_eq!(body["data"]["total"], 0);
    let (_, body) =
        search("/api/v1/marketplace/vendors?q=alphaunique&budgetMax=9500000".into()).await;
    assert_eq!(body["data"]["total"], 1);
    let (_, body) =
        search("/api/v1/marketplace/vendors?q=alphaunique&date=2027-01-10".into()).await;
    assert_eq!(body["data"]["total"], 0, "unavailable date excluded");
    let (_, body) =
        search("/api/v1/marketplace/vendors?q=alphaunique&date=2027-01-11".into()).await;
    assert_eq!(body["data"]["total"], 1);
    let (_, body) = search("/api/v1/marketplace/vendors?q=alphaunique&style=han-quoc".into()).await;
    assert_eq!(body["data"]["total"], 1);
    let (_, body) = search("/api/v1/marketplace/vendors?q=alphaunique&minRating=1".into()).await;
    assert_eq!(
        body["data"]["total"], 0,
        "no reviews yet, minRating excludes"
    );

    // Pagination over demo + alpha studios in Hà Nội.
    let (_, body) = search(
        "/api/v1/marketplace/vendors?category=studio&province=ha-noi&page=1&pageSize=1&sort=price_asc"
            .into(),
    )
    .await;
    assert_eq!(body["data"]["items"].as_array().expect("items").len(), 1);
    assert!(body["data"]["total"].as_i64().expect("total") >= 2);
    assert_eq!(body["data"]["page"], 1);
    assert_eq!(body["data"]["pageSize"], 1);

    // Detail + packages + SEO page.
    let (status, body) = search(format!("/api/v1/marketplace/vendors/{slug}")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["packages"].as_array().expect("packages").len(),
        1
    );
    assert!(body["data"]["coupons"].is_array());
    assert!(body["data"]["reviews"].is_array());
    assert_eq!(body["data"]["description"], "Mô tả chi tiết");
    let (_, body) = search(format!("/api/v1/marketplace/vendors/{slug}/packages")).await;
    assert_eq!(body["data"]["items"][0]["id"], package_id);
    let (status, body) =
        search("/api/v1/marketplace/categories/studio/provinces/ha-noi".into()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["category"]["slug"], "studio");
    assert_eq!(body["data"]["province"]["name"], "Hà Nội");
    assert!(body["data"]["vendors"]
        .as_array()
        .expect("vendors")
        .iter()
        .any(|vendor| vendor["slug"] == slug));
    assert_ne!(body["data"]["guides"].as_array().expect("guides").len(), 0);

    // Deleting a package deactivates it and it leaves the public list.
    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/api/v1/organizations/{org_id}/service-packages/{package_id}"),
        Some(&owner),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["active"], false);
    let (_, body) = search(format!("/api/v1/marketplace/vendors/{slug}/packages")).await;
    assert_eq!(body["data"]["items"].as_array().expect("items").len(), 0);
}

#[tokio::test]
async fn rfq_leads_quotes_messages_and_cross_tenant_isolation() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-rfq@example.com").await;
    let (owner_a, org_a, slug_a) = make_public_vendor(
        &app,
        &admin,
        "vendor-a@example.com",
        (
            "Studio RFQ Alpha",
            "studio-rfq-alpha",
            "studio",
            "Hà Nội",
            10_000_000,
        ),
    )
    .await;
    let (owner_b, org_b, _) = make_public_vendor(
        &app,
        &admin,
        "vendor-b@example.com",
        (
            "Studio RFQ Beta",
            "studio-rfq-beta",
            "studio",
            "Hà Nội",
            12_000_000,
        ),
    )
    .await;
    let (couple, _) = register(&app, "couple-rfq@example.com", "Cặp Đôi RFQ").await;
    let project = create_project(&app, &couple).await;

    // Profile view feeds the lead report.
    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/marketplace/vendors/{slug_a}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let rfq_body = json!({
        "weddingProjectId": project,
        "vendorOrganizationIds": [org_a, org_b],
        "category": "studio",
        "eventDate": "2027-03-15",
        "province": "Hà Nội",
        "venue": "Nhà riêng",
        "guestCount": 200,
        "budgetMinVnd": 10_000_000,
        "budgetMaxVnd": 30_000_000,
        "needs": "Chụp phóng sự + album",
        "sharePhone": false,
    });
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/quote-requests",
        Some(&couple),
        Some(rfq_body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "rfq: {body}");
    let request_id = body["data"]["id"].as_str().expect("request id").to_owned();
    let leads = body["data"]["leads"].as_array().expect("leads").clone();
    assert_eq!(leads.len(), 2);
    let lead_a = leads
        .iter()
        .find(|lead| lead["organizationId"] == org_a)
        .expect("lead a")
        .clone();
    let lead_a_id = lead_a["id"].as_str().expect("lead id").to_owned();
    // Phone is not shared without consent.
    assert_eq!(lead_a["request"]["phone"], Value::Null);
    assert_eq!(lead_a["request"]["needs"], "Chụp phóng sự + album");

    // Duplicate RFQ (same vendor/date/category) is a 409.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/quote-requests",
        Some(&couple),
        Some(rfq_body),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "DUPLICATE_QUOTE_REQUEST");

    // Cross-tenant: vendor B cannot read vendor A leads; couple B cannot
    // read couple A RFQ.
    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/organizations/{org_a}/leads"),
        Some(&owner_b),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (couple_b, _) = register(&app, "couple-rfq-b@example.com", "Cặp Đôi B").await;
    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/quote-requests/{request_id}"),
        Some(&couple_b),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Messaging: thread per lead, only couple + that vendor.
    let (status, body) = call(&app, "GET", "/api/v1/message-threads", Some(&couple), None).await;
    assert_eq!(status, StatusCode::OK);
    let threads = body["data"]["items"].as_array().expect("threads").clone();
    assert_eq!(threads.len(), 2);
    let thread_a = threads
        .iter()
        .find(|thread| thread["organizationId"] == org_a)
        .expect("thread a")
        .clone();
    let thread_a_id = thread_a["id"].as_str().expect("thread id").to_owned();
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/message-threads/{thread_a_id}/messages"),
        Some(&couple),
        Some(json!({ "body": "Chào studio, ngày 15/3 còn lịch không ạ?" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/message-threads/{thread_a_id}/messages"),
        Some(&owner_b),
        Some(json!({ "body": "Chen ngang" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "vendor B outside thread A");
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/message-threads/{thread_a_id}/messages"),
        Some(&owner_a),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["items"].as_array().expect("messages").len(), 1);

    // Quote v1: VAT added on top. 2x10tr + 1x5tr = 25tr, VAT 10% = 2.5tr.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/leads/{lead_a_id}/quotes"),
        Some(&owner_a),
        Some(json!({
            "validUntil": "2027-02-01",
            "lineItems": [
                { "label": "Chụp phóng sự", "quantity": 2, "unitPriceVnd": 10_000_000 },
                { "label": "Album", "quantity": 1, "unitPriceVnd": 5_000_000 },
            ],
            "vatIncluded": false,
            "vatRatePercent": 10,
            "terms": "Cọc 30%",
            "excludes": ["Di chuyển"],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "quote v1: {body}");
    assert_eq!(body["data"]["version"], 1);
    assert_eq!(body["data"]["subtotalVnd"], 25_000_000);
    assert_eq!(body["data"]["vatAmountVnd"], 2_500_000);
    assert_eq!(body["data"]["totalVnd"], 27_500_000);
    assert_eq!(body["data"]["lineItems"][0]["amountVnd"], 20_000_000);

    // Quote v2 supersedes v1; VAT included in price.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/leads/{lead_a_id}/quotes"),
        Some(&owner_a),
        Some(json!({
            "validUntil": "2027-02-15",
            "lineItems": [
                { "label": "Gói trọn", "quantity": 2, "unitPriceVnd": 11_000_000 },
            ],
            "vatIncluded": true,
            "vatRatePercent": 10,
            "terms": "Cọc 30%, đã gồm VAT",
            "excludes": [],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "quote v2: {body}");
    assert_eq!(body["data"]["version"], 2);
    assert_eq!(body["data"]["subtotalVnd"], 22_000_000);
    assert_eq!(body["data"]["vatAmountVnd"], 2_000_000);
    assert_eq!(body["data"]["totalVnd"], 22_000_000);

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/quote-requests/{request_id}"),
        Some(&couple),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let quotes = body["data"]["quotes"].as_array().expect("quotes").clone();
    assert_eq!(quotes.len(), 2);
    assert_eq!(quotes[0]["status"], "superseded");
    assert_eq!(quotes[1]["status"], "active");
    let lead_view = body["data"]["leads"]
        .as_array()
        .expect("leads")
        .iter()
        .find(|lead| lead["id"] == lead_a_id)
        .expect("lead")
        .clone();
    assert_eq!(lead_view["status"], "responded");
    assert!(lead_view["respondedAt"].is_string());

    // Comparison shows only the current quote per vendor.
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/quote-requests/{request_id}/comparison"),
        Some(&couple),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let comparison = body["data"]["quotes"]
        .as_array()
        .expect("comparison")
        .clone();
    assert_eq!(comparison.len(), 1);
    assert_eq!(comparison[0]["version"], 2);

    // Lead report from real events.
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/organizations/{org_a}/lead-reports"),
        Some(&owner_a),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["profileViews"], 1);
    assert_eq!(body["data"]["rfqCount"], 1);
    assert_eq!(body["data"]["respondedCount"], 1);
    assert_eq!(body["data"]["responseRate"], 1.0);
    assert_eq!(body["data"]["quoteCount"], 2);
    assert!(body["data"]["avgResponseHours"].is_number());
}

#[tokio::test]
async fn rfq_anti_spam_rate_limit() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-spam@example.com").await;
    let (_, org_id, _) = make_public_vendor(
        &app,
        &admin,
        "vendor-spam@example.com",
        (
            "Studio Spamcheck",
            "studio-spamcheck",
            "studio",
            "Hà Nội",
            10_000_000,
        ),
    )
    .await;
    let (couple, _) = register(&app, "couple-spam@example.com", "Cặp Đôi Spam").await;
    let project = create_project(&app, &couple).await;
    for day in 1..=10 {
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/quote-requests",
            Some(&couple),
            Some(json!({
                "weddingProjectId": project,
                "vendorOrganizationIds": [org_id],
                "category": "studio",
                "eventDate": format!("2027-04-{day:02}"),
                "sharePhone": true,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "rfq {day}: {body}");
        // sharePhone=true exposes the couple phone to the vendor lead.
        assert!(body["data"]["leads"][0]["request"]["phone"]
            .as_str()
            .is_some_and(|phone| phone.starts_with("090")));
    }
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/quote-requests",
        Some(&couple),
        Some(json!({
            "weddingProjectId": project,
            "vendorOrganizationIds": [org_id],
            "category": "studio",
            "eventDate": "2027-04-20",
            "sharePhone": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "RATE_LIMITED");
}

#[tokio::test]
async fn coupon_edge_cases_and_empty_slot() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-coupon@example.com").await;
    let (owner, org_id, _) = make_public_vendor(
        &app,
        &admin,
        "vendor-coupon@example.com",
        (
            "Sảnh Couponcheck",
            "sanh-couponcheck",
            "venue",
            "Hà Nội",
            100_000_000,
        ),
    )
    .await;
    let (couple, _) = register(&app, "couple-coupon@example.com", "Cặp Đôi Coupon").await;

    let create = |body: Value| {
        let app = app.clone();
        let owner = owner.clone();
        let org_id = org_id.clone();
        async move {
            call(
                &app,
                "POST",
                &format!("/api/v1/organizations/{org_id}/coupons"),
                Some(&owner),
                Some(body),
            )
            .await
        }
    };
    let (status, _) = create(json!({
        "code": "HETHAN", "title": "Đã hết hạn", "kind": "standard",
        "discountType": "percent", "discountValue": 10,
        "validFrom": "2020-01-01", "validUntil": "2020-12-31", "active": true,
    }))
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = create(json!({
        "code": "TRAN50", "title": "Giảm 50% tối đa 1tr", "kind": "standard",
        "discountType": "percent", "discountValue": 50, "maxDiscountVnd": 1_000_000,
        "active": true,
    }))
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = create(json!({
        "code": "MOTLUOT", "title": "Chỉ một lượt", "kind": "standard",
        "discountType": "fixed", "discountValue": 500_000, "usageLimit": 1,
        "active": true,
    }))
    .await;
    assert_eq!(status, StatusCode::CREATED);
    // Empty-slot: Mondays only (2027-01-04 is a Monday, 01-05 Tuesday).
    let (status, _) = create(json!({
        "code": "THUHAI", "title": "Lịch trống thứ hai", "kind": "empty_slot",
        "discountType": "percent", "discountValue": 20,
        "weekdays": [1], "categories": ["venue"], "provinces": ["Hà Nội"],
        "eventDateFrom": "2027-01-01", "eventDateTo": "2027-12-31",
        "active": true,
    }))
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let validate = |uri: String| {
        let app = app.clone();
        let couple = couple.clone();
        async move { call(&app, "GET", &uri, Some(&couple), None).await }
    };
    let (_, body) = validate(format!(
        "/api/v1/coupons/validate?code=HETHAN&organizationId={org_id}&amountVnd=10000000"
    ))
    .await;
    assert_eq!(body["data"]["valid"], false);
    assert_eq!(body["data"]["reasonCode"], "COUPON_EXPIRED");

    let (_, body) = validate(format!(
        "/api/v1/coupons/validate?code=TRAN50&organizationId={org_id}&amountVnd=10000000"
    ))
    .await;
    assert_eq!(body["data"]["valid"], true);
    assert_eq!(body["data"]["discountVnd"], 1_000_000, "cap applies");

    let (_, body) = validate(format!(
        "/api/v1/coupons/validate?code=THUHAI&organizationId={org_id}&category=venue&province=ha-noi&eventDate=2027-01-04&amountVnd=100000000"
    ))
    .await;
    assert_eq!(body["data"]["valid"], true, "monday empty slot: {body}");
    assert_eq!(body["data"]["discountVnd"], 20_000_000);
    let (_, body) = validate(format!(
        "/api/v1/coupons/validate?code=THUHAI&organizationId={org_id}&category=venue&province=ha-noi&eventDate=2027-01-05&amountVnd=100000000"
    ))
    .await;
    assert_eq!(body["data"]["valid"], false);
    assert_eq!(body["data"]["reasonCode"], "COUPON_WEEKDAY");

    // Empty-slot offers listing respects the weekday too.
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/empty-slot-offers?province=ha-noi&category=venue&date=2027-01-04",
        None,
        None,
    )
    .await;
    assert!(body["data"]["items"]
        .as_array()
        .expect("offers")
        .iter()
        .any(|offer| offer["coupon"]["code"] == "THUHAI"));
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/empty-slot-offers?province=ha-noi&category=venue&date=2027-01-05",
        None,
        None,
    )
    .await;
    assert!(!body["data"]["items"]
        .as_array()
        .expect("offers")
        .iter()
        .any(|offer| offer["coupon"]["code"] == "THUHAI"));

    // Usage limit: first redeem ok, second rejected.
    let redeem = json!({
        "code": "MOTLUOT", "organizationId": org_id, "amountVnd": 10_000_000,
    });
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/coupons/redeem",
        Some(&couple),
        Some(redeem.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["discountVnd"], 500_000);
    assert_eq!(body["data"]["coupon"]["usedCount"], 1);
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/coupons/redeem",
        Some(&couple),
        Some(redeem),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (_, body) = validate(format!(
        "/api/v1/coupons/validate?code=MOTLUOT&organizationId={org_id}&amountVnd=10000000"
    ))
    .await;
    assert_eq!(body["data"]["valid"], false);
    assert_eq!(body["data"]["reasonCode"], "COUPON_USAGE_LIMIT");

    // Platform coupon (organizationId null) validates without a vendor.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/admin/coupons",
        Some(&admin),
        Some(json!({
            "code": "NENTANG5", "title": "Ưu đãi nền tảng", "kind": "standard",
            "discountType": "percent", "discountValue": 5, "active": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["organizationId"], Value::Null);
    assert_eq!(body["data"]["costBearer"], "platform");
    let (_, body) =
        validate("/api/v1/coupons/validate?code=NENTANG5&amountVnd=20000000".into()).await;
    assert_eq!(body["data"]["valid"], true);
    assert_eq!(body["data"]["discountVnd"], 1_000_000);
}

#[tokio::test]
async fn review_gate_aggregation_and_moderation_hide() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-review@example.com").await;
    let (owner, org_id, slug) = make_public_vendor(
        &app,
        &admin,
        "vendor-review@example.com",
        (
            "Studio Reviewcheck",
            "studio-reviewcheck",
            "studio",
            "Hà Nội",
            10_000_000,
        ),
    )
    .await;
    let (couple, couple_id) = register(&app, "couple-review@example.com", "Cặp Đôi Review").await;
    let booking_id = Uuid::new_v4();

    // No completed booking -> 403 review_not_eligible.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/bookings/{booking_id}/review"),
        Some(&couple),
        Some(json!({ "rating": 5, "body": "Rất tốt" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["error"]["code"], "review_not_eligible");

    // GĐ3 will record this on booking completion; tests seed it directly.
    store
        .record_booking_completion(BookingCompletion {
            booking_id,
            wedding_project_id: None,
            couple_user_id: Uuid::parse_str(&couple_id).expect("couple uuid"),
            organization_id: Uuid::parse_str(&org_id).expect("org uuid"),
            completed_at: Utc::now(),
        })
        .await
        .expect("record completion");
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/bookings/{booking_id}/review"),
        Some(&couple),
        Some(json!({ "rating": 5, "body": "Đội ngũ rất chuyên nghiệp" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["status"], "pending_moderation");
    let review_id = body["data"]["id"].as_str().expect("review id").to_owned();

    // Pending review is not public and does not move the rating.
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/marketplace/vendors/{slug}/reviews"),
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["items"].as_array().expect("items").len(), 0);
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/vendors?q=reviewcheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["items"][0]["ratingCount"], 0);

    // Admin publishes; aggregation and vendor reply work.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/reviews/{review_id}"),
        Some(&admin),
        Some(json!({ "status": "published" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_id}/reviews/{review_id}/reply"),
        Some(&owner),
        Some(json!({ "reply": "Cảm ơn hai bạn!" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["reply"], "Cảm ơn hai bạn!");
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/marketplace/vendors/{slug}/reviews"),
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["items"].as_array().expect("items").len(), 1);
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/vendors?q=reviewcheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["items"][0]["ratingAverage"], 5.0);
    assert_eq!(body["data"]["items"][0]["ratingCount"], 1);

    // One review per booking.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/bookings/{booking_id}/review"),
        Some(&couple),
        Some(json!({ "rating": 4, "body": "Lần nữa" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    // Report + moderation hide removes the vendor from public surfaces.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/reports",
        Some(&couple),
        Some(json!({
            "targetType": "vendor",
            "targetId": org_id,
            "reason": "Thông tin sai lệch",
            "detail": "Giá niêm yết không đúng",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let report_id = body["data"]["id"].as_str().expect("report id").to_owned();
    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/admin/moderation/reports",
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["data"]["items"]
        .as_array()
        .expect("reports")
        .iter()
        .any(|report| report["id"] == report_id && report["status"] == "open"));
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/admin/moderation/reports/{report_id}/resolve"),
        Some(&admin),
        Some(json!({ "action": "hide", "note": "Đã xác minh vi phạm" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["status"], "resolved");
    assert_eq!(
        body["data"]["history"].as_array().expect("history").len(),
        1
    );
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/vendors?q=reviewcheck",
        None,
        None,
    )
    .await;
    assert_eq!(
        body["data"]["total"], 0,
        "hidden vendor leaves public search"
    );
    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/marketplace/vendors/{slug}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Restore brings the verified vendor back.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/admin/moderation/reports/{report_id}/resolve"),
        Some(&admin),
        Some(json!({ "action": "restore", "note": "Đã khắc phục" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/vendors?q=reviewcheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["total"], 1);
}

#[tokio::test]
async fn favorites_share_combo_and_recommendations() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-fav@example.com").await;
    let (owner_a, org_a, _) = make_public_vendor(
        &app,
        &admin,
        "vendor-fav-a@example.com",
        (
            "Studio Favcheck Alpha",
            "studio-favcheck-alpha",
            "studio",
            "Hà Nội",
            10_000_000,
        ),
    )
    .await;
    let (_, org_b, _) = make_public_vendor(
        &app,
        &admin,
        "vendor-fav-b@example.com",
        (
            "Makeup Favcheck Beta",
            "makeup-favcheck-beta",
            "makeup",
            "Đà Nẵng",
            4_000_000,
        ),
    )
    .await;
    // Featured label on B must not outrank a better match.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/organizations/{org_b}/featured"),
        Some(&admin),
        Some(json!({ "featured": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (couple, _) = register(&app, "couple-fav@example.com", "Cặp Đôi Fav").await;
    let project = create_project(&app, &couple).await;
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/favorites"),
        Some(&couple),
        Some(json!({ "vendorOrganizationId": org_a, "note": "Thích phong cách này" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let favorite_id = body["data"]["id"].as_str().expect("favorite id").to_owned();
    assert_eq!(body["data"]["vendor"]["slug"], "studio-favcheck-alpha");
    // Idempotent duplicate save.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/favorites"),
        Some(&couple),
        Some(json!({ "vendorOrganizationId": org_a, "note": "Lần nữa" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["id"], favorite_id);
    let (status, body) = call(
        &app,
        "PATCH",
        &format!("/api/v1/wedding-projects/{project}/favorites/{favorite_id}"),
        Some(&couple),
        Some(json!({ "note": "Đã chốt concept" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["note"], "Đã chốt concept");

    // Share token -> read-only public shortlist with notes.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/favorites/share"),
        Some(&couple),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let token = body["data"]["token"].as_str().expect("token").to_owned();
    assert!(body["data"]["path"]
        .as_str()
        .expect("path")
        .contains(&token));
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/public/shortlists/{token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items = body["data"]["items"].as_array().expect("items").clone();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["slug"], "studio-favcheck-alpha");
    assert_eq!(items[0]["note"], "Đã chốt concept");
    let (status, _) = call(
        &app,
        "GET",
        "/api/v1/public/shortlists/khong-ton-tai",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Combo share validation + pending members + published combo.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/combos"),
        Some(&owner_a),
        Some(json!({
            "title": "Combo sai tỷ lệ",
            "memberOrganizationIds": [org_a, org_b],
            "priceFromVnd": 13_000_000,
            "revenueShares": [
                { "organizationId": org_a, "percent": 60 },
                { "organizationId": org_b, "percent": 30 },
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/combos"),
        Some(&owner_a),
        Some(json!({
            "title": "Combo Favcheck",
            "description": "Studio + makeup",
            "category": "studio",
            "memberOrganizationIds": [org_a, org_b],
            "priceFromVnd": 13_000_000,
            "revenueShares": [
                { "organizationId": org_a, "percent": 70 },
                { "organizationId": org_b, "percent": 30 },
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["status"], "published");
    assert_eq!(
        body["data"]["members"].as_array().expect("members").len(),
        2
    );
    let (_, body) = call(&app, "GET", "/api/v1/marketplace/combos", None, None).await;
    assert!(body["data"]["items"]
        .as_array()
        .expect("combos")
        .iter()
        .any(|combo| combo["title"] == "Combo Favcheck"));

    // Combo with an unverified member stays pending and non-public.
    let (owner_c, _) = register(&app, "vendor-fav-c@example.com", "Gamma").await;
    let (_, body) = call(
        &app,
        "POST",
        "/api/v1/organizations",
        Some(&owner_c),
        Some(json!({ "name": "Studio Gamma Chưa Duyệt", "kind": "studio" })),
    )
    .await;
    let org_c = body["data"]["organization"]["id"]
        .as_str()
        .expect("org c")
        .to_owned();
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/organizations/{org_a}/combos"),
        Some(&owner_a),
        Some(json!({
            "title": "Combo chờ thành viên",
            "memberOrganizationIds": [org_a, org_c],
            "priceFromVnd": 13_000_000,
            "revenueShares": [
                { "organizationId": org_a, "percent": 50 },
                { "organizationId": org_c, "percent": 50 },
            ],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["status"], "pending_members");
    let (_, body) = call(&app, "GET", "/api/v1/marketplace/combos", None, None).await;
    assert!(!body["data"]["items"]
        .as_array()
        .expect("combos")
        .iter()
        .any(|combo| combo["title"] == "Combo chờ thành viên"));

    // Explainable recommendations: best match first with reasons, featured
    // disclosed but not boosted.
    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/recommendations?category=studio&province=ha-noi&style=han-quoc&budgetMax=15000000&date=2027-03-15",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items = body["data"]["items"].as_array().expect("items").clone();
    assert_ne!(items.len(), 0);
    let alpha = items
        .iter()
        .find(|item| item["vendor"]["slug"] == "studio-favcheck-alpha")
        .expect("alpha recommended")
        .clone();
    let reasons = alpha["reasons"].as_array().expect("reasons").clone();
    assert!(reasons.len() >= 4, "explainable reasons: {reasons:?}");
    assert!(reasons
        .iter()
        .any(|reason| reason.as_str().expect("reason").contains("ngân sách")));
    assert!(reasons
        .iter()
        .any(|reason| reason.as_str().expect("reason").contains("phong cách")));
    // The featured makeup vendor in Đà Nẵng is filtered out by category;
    // in an unfiltered call its featured label is disclosed in reasons.
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/recommendations?province=da-nang",
        None,
        None,
    )
    .await;
    let beta = body["data"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["vendor"]["slug"] == "makeup-favcheck-beta")
        .expect("beta recommended")
        .clone();
    assert!(beta["reasons"]
        .as_array()
        .expect("reasons")
        .iter()
        .any(|reason| reason
            .as_str()
            .expect("reason")
            .contains("không ảnh hưởng thứ hạng")));
}

#[tokio::test]
async fn freelancer_lifecycle_and_guides_admin() {
    let (app, store) = test_app();
    let admin = make_admin(&app, &store, "admin-free@example.com").await;
    let (freelancer, _) = register(&app, "free-one@example.com", "Nhiếp Ảnh Tự Do").await;
    let (status, body) = call(
        &app,
        "PUT",
        "/api/v1/freelancer-profile",
        Some(&freelancer),
        Some(json!({
            "name": "Photographer Freecheck",
            "slug": "photographer-freecheck",
            "role": "photographer",
            "intro": "Chụp phóng sự cưới",
            "province": "Hà Nội",
            "styles": ["phóng sự"],
            "priceFromVnd": 6_000_000,
            "experienceYears": 5,
            "availabilityEnabled": true,
            "status": "draft",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["status"], "draft");
    let freelancer_id = body["data"]["id"]
        .as_str()
        .expect("freelancer id")
        .to_owned();

    // Draft/pending freelancers are not public.
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/freelancers?q=freecheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["total"], 0);
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/freelancer-profile/publish",
        Some(&freelancer),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "pending");
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/freelancers?q=freecheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["total"], 0, "pending review stays hidden");

    // Non-admin cannot verify.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/freelancers/{freelancer_id}"),
        Some(&freelancer),
        Some(json!({ "status": "verified" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/freelancers/{freelancer_id}"),
        Some(&admin),
        Some(json!({ "status": "verified", "featured": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["verified"], true);
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/freelancers?role=photographer&province=ha-noi&q=freecheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["total"], 1);
    assert_eq!(body["data"]["items"][0]["featured"], true);
    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/freelancers/photographer-freecheck",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["experienceYears"], 5);

    // Guides: admin creates + publishes, public reads, non-admin denied.
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/admin/guides",
        Some(&freelancer),
        Some(json!({ "title": "Bài trái phép", "body": "Nội dung" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/admin/guides",
        Some(&admin),
        Some(json!({
            "title": "Cẩm nang Guidecheck ăn hỏi",
            "slug": "cam-nang-guidecheck",
            "excerpt": "Tóm tắt guidecheck",
            "body": "Nội dung đầy đủ guidecheck",
            "category": "studio",
            "region": "Miền Bắc",
            "tags": ["ăn hỏi"],
            "status": "published",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(body["data"]["publishedAt"].is_string());
    let guide_id = body["data"]["id"].as_str().expect("guide id").to_owned();
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/guides?category=studio&region=mien-bac&q=guidecheck",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["items"].as_array().expect("guides").len(), 1);
    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/marketplace/guides/cam-nang-guidecheck",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["body"], "Nội dung đầy đủ guidecheck");
    // Unpublishing via PATCH hides it again.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/guides/{guide_id}"),
        Some(&admin),
        Some(json!({ "status": "draft" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(
        &app,
        "GET",
        "/api/v1/marketplace/guides/cam-nang-guidecheck",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn demo_catalogue_is_labelled_and_unrated() {
    let (app, _store) = test_app();
    let (status, body) = call(&app, "GET", "/api/v1/marketplace/vendors", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let items = body["data"]["items"].as_array().expect("items").clone();
    assert!(items.len() >= 6, "demo vendors seeded: {}", items.len());
    assert!(items.iter().all(|item| item["isDemo"] == true));
    assert!(items
        .iter()
        .all(|item| item["ratingCount"] == 0 && item["ratingAverage"] == 0.0));
    let (_, body) = call(&app, "GET", "/api/v1/marketplace/freelancers", None, None).await;
    assert!(body["data"]["total"].as_i64().expect("total") >= 4);
    let (_, body) = call(&app, "GET", "/api/v1/marketplace/guides", None, None).await;
    assert!(body["data"]["items"].as_array().expect("guides").len() >= 4);
    let (_, body) = call(&app, "GET", "/api/v1/marketplace/combos", None, None).await;
    assert_ne!(body["data"]["items"].as_array().expect("combos").len(), 0);
}
