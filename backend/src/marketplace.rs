//! Marketplace (GĐ2, features #35-#52): public vendor/freelancer catalogue
//! with verification gating, SEO category x province pages, explainable
//! recommendations, standardized RFQ -> leads -> versioned quotes,
//! in-platform messaging, favorites/shortlist sharing, coupons and
//! empty-slot offers, multi-vendor combos, post-booking reviews,
//! content reports/moderation, lead reporting and wedding guides.
//!
//! Storage follows the GĐ1 JSONB aggregate pattern: one table per kind,
//! `scope_id` is the isolation key (organization / wedding project /
//! user / thread). Public surfaces only ever expose published + verified
//! + not-hidden profiles; cross-tenant ids answer `NOT_A_MEMBER`/`NOT_FOUND`.
//!
//! Assumed configuration defaults (no pricing/product decision taken
//! here; revisit when Walter chốt): RFQ anti-spam 10 requests/user/hour,
//! duplicate RFQ window 7 days, max 10 vendors per RFQ, list pageSize
//! default 20 (max 100), recommendations capped at 20, message body max
//! 4000 chars, and a default VAT rate of 8% when a quote does not state
//! one. Demo catalogue rows (isDemo=true, ratings 0) are seeded at
//! runtime outside production only.

use crate::audit;
use crate::auth::{hash_token, AuthUser};
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::{MarketplaceEntity, Organization, User};
use crate::notifications;
use crate::orgs::slugify;
use crate::rbac::{
    Principal, ROLE_PLATFORM_ADMIN, ROLE_VENDOR_MANAGER, ROLE_VENDOR_OWNER, ROLE_VENDOR_STAFF,
};
use crate::routes::RequestId;
use crate::seed_data;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;

const VENDOR_PROFILES: &str = "vendor_profiles";
const SERVICE_PACKAGES: &str = "service_packages";
const FREELANCER_PROFILES: &str = "freelancer_profiles";
const GUIDES: &str = "guides";
const QUOTE_REQUESTS: &str = "quote_requests";
const VENDOR_LEADS: &str = "vendor_leads";
const VENDOR_QUOTES: &str = "vendor_quotes";
const MESSAGE_THREADS: &str = "message_threads";
const MESSAGES: &str = "messages";
const FAVORITES: &str = "favorites";
const SHORTLIST_SHARES: &str = "shortlist_shares";
const COUPONS: &str = "coupons";
const COUPON_REDEMPTIONS: &str = "coupon_redemptions";
const VENDOR_COMBOS: &str = "vendor_combos";
const REVIEWS: &str = "reviews";
const CONTENT_REPORTS: &str = "content_reports";
const ANALYTICS_EVENTS: &str = "analytics_events";
const BOOKING_COMPLETIONS: &str = "booking_completions";

const ORG_MANAGERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER];
const ORG_MEMBERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER, ROLE_VENDOR_STAFF];

// Assumed defaults; see module docs.
const RFQ_MAX_PER_HOUR: usize = 10;
const RFQ_DUPLICATE_WINDOW_DAYS: i64 = 7;
const RFQ_MAX_VENDORS: usize = 10;
const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;
const RECOMMENDATION_LIMIT: usize = 20;
const MESSAGE_MAX_CHARS: usize = 4000;
const DEFAULT_VAT_RATE_PERCENT: f64 = 8.0;

pub fn router() -> Router<AppState> {
    Router::new()
        // Public catalogue (#35-#38, #45, #46, #48, #49, #52)
        .route("/api/v1/marketplace/vendors", get(list_vendors))
        .route("/api/v1/marketplace/vendors/{slug}", get(vendor_detail))
        .route(
            "/api/v1/marketplace/vendors/{slug}/packages",
            get(vendor_packages),
        )
        .route(
            "/api/v1/marketplace/vendors/{slug}/reviews",
            get(vendor_reviews),
        )
        .route(
            "/api/v1/marketplace/categories/{category_slug}/provinces/{province_slug}",
            get(category_province_page),
        )
        .route("/api/v1/marketplace/freelancers", get(list_freelancers))
        .route(
            "/api/v1/marketplace/freelancers/{slug}",
            get(freelancer_detail),
        )
        .route("/api/v1/marketplace/recommendations", get(recommendations))
        .route("/api/v1/marketplace/guides", get(list_guides))
        .route("/api/v1/marketplace/guides/{slug}", get(guide_detail))
        .route("/api/v1/marketplace/combos", get(list_combos))
        .route(
            "/api/v1/marketplace/empty-slot-offers",
            get(empty_slot_offers),
        )
        .route("/api/v1/public/shortlists/{token}", get(public_shortlist))
        // Freelancer self-service (#48)
        .route(
            "/api/v1/freelancer-profile",
            get(get_own_freelancer).put(put_own_freelancer),
        )
        .route(
            "/api/v1/freelancer-profile/publish",
            post(publish_own_freelancer),
        )
        // Vendor storefront, packages, coupons, combos, leads (#35, #36,
        // #39, #40, #44-#46, #50)
        .route(
            "/api/v1/organizations/{id}/vendor-profile",
            get(get_vendor_profile).put(put_vendor_profile),
        )
        .route(
            "/api/v1/organizations/{id}/vendor-profile/publish",
            post(publish_vendor_profile),
        )
        .route(
            "/api/v1/organizations/{id}/service-packages",
            get(list_org_packages).post(create_org_package),
        )
        .route(
            "/api/v1/organizations/{id}/service-packages/{package_id}",
            patch(patch_org_package).delete(delete_org_package),
        )
        .route(
            "/api/v1/organizations/{id}/coupons",
            get(list_org_coupons).post(create_org_coupon),
        )
        .route(
            "/api/v1/organizations/{id}/coupons/{coupon_id}",
            patch(patch_org_coupon),
        )
        .route(
            "/api/v1/organizations/{id}/combos",
            get(list_org_combos).post(create_org_combo),
        )
        .route("/api/v1/organizations/{id}/leads", get(list_leads))
        .route(
            "/api/v1/organizations/{id}/leads/{lead_id}",
            get(get_lead).patch(patch_lead),
        )
        .route(
            "/api/v1/organizations/{id}/leads/{lead_id}/quotes",
            post(create_quote),
        )
        .route("/api/v1/organizations/{id}/lead-reports", get(lead_report))
        .route(
            "/api/v1/organizations/{id}/reviews/{review_id}/reply",
            post(reply_review),
        )
        // Couple RFQ, comparison, messaging, favorites (#39-#41, #47)
        .route(
            "/api/v1/quote-requests",
            post(create_quote_request).get(list_quote_requests),
        )
        .route(
            "/api/v1/quote-requests/{request_id}",
            get(get_quote_request),
        )
        .route(
            "/api/v1/quote-requests/{request_id}/cancel",
            post(cancel_quote_request),
        )
        .route(
            "/api/v1/quote-requests/{request_id}/comparison",
            get(quote_comparison),
        )
        .route("/api/v1/message-threads", get(list_threads))
        .route(
            "/api/v1/message-threads/{thread_id}/messages",
            get(list_messages).post(create_message),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/favorites",
            get(list_favorites).post(create_favorite),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/favorites/share",
            post(share_favorites),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/favorites/{favorite_id}",
            patch(patch_favorite).delete(delete_favorite),
        )
        // Coupons (#44, #45), reviews (#42), reports (#51)
        .route("/api/v1/coupons/validate", get(validate_coupon))
        .route("/api/v1/coupons/redeem", post(redeem_coupon))
        .route("/api/v1/bookings/{booking_id}/review", post(create_review))
        .route("/api/v1/reports", post(create_report))
        // Platform admin: verification, featured, guides, coupons,
        // freelancer review, review moderation, report queue (#43, #51, #52)
        .route(
            "/api/v1/admin/vendor-verifications",
            get(admin_vendor_verifications),
        )
        .route(
            "/api/v1/admin/organizations/{id}/verification",
            post(admin_set_verification),
        )
        .route(
            "/api/v1/admin/organizations/{id}/featured",
            patch(admin_set_featured),
        )
        .route(
            "/api/v1/admin/freelancers/{id}",
            patch(admin_patch_freelancer),
        )
        .route("/api/v1/admin/guides", post(admin_create_guide))
        .route("/api/v1/admin/guides/{id}", patch(admin_patch_guide))
        .route("/api/v1/admin/coupons", post(admin_create_coupon))
        .route("/api/v1/admin/reviews/{id}", patch(admin_patch_review))
        .route("/api/v1/admin/moderation/reports", get(admin_list_reports))
        .route(
            "/api/v1/admin/moderation/reports/{id}/resolve",
            post(admin_resolve_report),
        )
}

// ---------------------------------------------------------------------------
// Payload helpers (same conventions as planning.rs)
// ---------------------------------------------------------------------------

fn s<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload.get(key).and_then(Value::as_str)
}

fn i(payload: &Value, key: &str) -> i64 {
    payload.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn b(payload: &Value, key: &str) -> bool {
    payload.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn arr<'a>(payload: &'a Value, key: &str) -> &'a [Value] {
    payload
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn str_arr(payload: &Value, key: &str) -> Vec<String> {
    arr(payload, key)
        .iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect()
}

fn uuid_of(payload: &Value, key: &str) -> Option<Uuid> {
    s(payload, key).and_then(|raw| Uuid::parse_str(raw).ok())
}

fn set(payload: &mut Value, key: &str, value: Value) {
    if let Some(object) = payload.as_object_mut() {
        object.insert(key.to_owned(), value);
    }
}

/// Shallow-merge a JSON patch object into a payload (allowed keys only).
fn merge_patch(payload: &mut Value, patch: &Value, allowed: &[&str]) {
    if let (Some(object), Some(patch_object)) = (payload.as_object_mut(), patch.as_object()) {
        for (key, value) in patch_object {
            if allowed.contains(&key.as_str()) {
                object.insert(key.clone(), value.clone());
            }
        }
    }
}

fn with_defaults(mut payload: Value, defaults: &Value) -> Value {
    if let (Some(object), Some(default_object)) = (payload.as_object_mut(), defaults.as_object()) {
        for (key, value) in default_object {
            object.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
    payload
}

fn require_fields(payload: &Value, fields: &[&str]) -> ApiResult<()> {
    for field in fields {
        let missing = match payload.get(field) {
            None | Some(Value::Null) => true,
            Some(Value::String(text)) => text.trim().is_empty(),
            Some(_) => false,
        };
        if missing {
            return Err(ApiError::validation(
                field,
                "REQUIRED",
                "Trường này là bắt buộc.",
            ));
        }
    }
    Ok(())
}

fn require_enum(payload: &Value, field: &str, allowed: &[&str], default: &str) -> ApiResult<()> {
    let value = s(payload, field).unwrap_or(default);
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(ApiError::validation(
            field,
            "INVALID_VALUE",
            "Giá trị không hợp lệ.",
        ))
    }
}

fn parse_date(raw: Option<&str>) -> Option<NaiveDate> {
    let raw = raw?;
    NaiveDate::parse_from_str(&raw[..raw.len().min(10)], "%Y-%m-%d").ok()
}

fn parse_datetime(raw: Option<&str>) -> Option<DateTime<Utc>> {
    let raw = raw?;
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|value| value.with_timezone(&Utc))
        .or_else(|| {
            parse_date(Some(raw))
                .and_then(|date| date.and_hms_opt(0, 0, 0))
                .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc))
        })
}

/// Diacritic-insensitive comparison key: "Hà Nội", "ha-noi" and "HA NOI"
/// all normalize to the same slug.
fn norm(raw: &str) -> String {
    slugify(raw)
}

fn norm_eq(left: &str, right: &str) -> bool {
    norm(left) == norm(right)
}

fn norm_contains(haystack: &[String], needle: &str) -> bool {
    haystack.iter().any(|value| norm_eq(value, needle))
}

fn paginate(
    items: Vec<Value>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> (Vec<Value>, i64, i64, i64) {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let total = i64::try_from(items.len()).unwrap_or(i64::MAX);
    let start = usize::try_from((page - 1) * page_size).unwrap_or(usize::MAX);
    let take = usize::try_from(page_size).unwrap_or(0);
    let page_items = items.into_iter().skip(start).take(take).collect();
    (page_items, total, page, page_size)
}

fn paged(items: Vec<Value>, page: Option<i64>, page_size: Option<i64>) -> Value {
    let (items, total, page, page_size) = paginate(items, page, page_size);
    json!({ "items": items, "total": total, "page": page, "pageSize": page_size })
}

// ---------------------------------------------------------------------------
// Entity access
// ---------------------------------------------------------------------------

async fn all(state: &AppState, kind: &str) -> ApiResult<Vec<MarketplaceEntity>> {
    state.store.marketplace_entities(kind).await
}

async fn create_entity(
    state: &AppState,
    kind: &str,
    scope_id: Option<Uuid>,
    payload: Value,
) -> ApiResult<MarketplaceEntity> {
    create_entity_with_id(state, kind, Uuid::new_v4(), scope_id, payload).await
}

async fn create_entity_with_id(
    state: &AppState,
    kind: &str,
    id: Uuid,
    scope_id: Option<Uuid>,
    payload: Value,
) -> ApiResult<MarketplaceEntity> {
    let now = Utc::now();
    state
        .store
        .put_marketplace_entity(MarketplaceEntity {
            kind: kind.to_owned(),
            id,
            scope_id,
            payload,
            created_at: now,
            updated_at: now,
        })
        .await
}

async fn save_entity(state: &AppState, entity: &MarketplaceEntity) -> ApiResult<MarketplaceEntity> {
    let mut entity = entity.clone();
    entity.updated_at = Utc::now();
    state.store.put_marketplace_entity(entity).await
}

async fn get_entity(state: &AppState, kind: &str, id: Uuid) -> ApiResult<MarketplaceEntity> {
    state
        .store
        .marketplace_entity(kind, id)
        .await?
        .ok_or_else(ApiError::not_found)
}

/// Entity must exist inside the given scope; anything else is a 404 so
/// another tenant's ids are indistinguishable from missing ones.
async fn get_scoped(
    state: &AppState,
    kind: &str,
    scope_id: Uuid,
    id: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let entity = get_entity(state, kind, id).await?;
    if entity.scope_id == Some(scope_id) {
        Ok(entity)
    } else {
        Err(ApiError::not_found())
    }
}

async fn audit_marketplace(
    state: &AppState,
    organization_id: Option<Uuid>,
    actor: Uuid,
    action: &str,
    resource_type: &str,
    resource_id: Uuid,
    details: Value,
) {
    audit::record(
        state,
        organization_id,
        Some(actor),
        action,
        resource_type,
        Some(resource_id.to_string()),
        details,
    )
    .await;
}

async fn notify_org_managers(
    state: &AppState,
    organization_id: Uuid,
    event_type: &str,
    vars: &[(&str, &str)],
) {
    if let Ok(memberships) = state.store.memberships_of_org(organization_id).await {
        for membership in memberships {
            if membership.status == "active" && ORG_MANAGERS.contains(&membership.role.as_str()) {
                let _ = notifications::notify(
                    state,
                    membership.user_id,
                    Some(organization_id),
                    event_type,
                    vars,
                )
                .await;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Access control
// ---------------------------------------------------------------------------

fn require_org_roles(
    principal: &Principal,
    organization_id: Uuid,
    roles: &[&str],
) -> ApiResult<()> {
    match principal.role_in_org(organization_id) {
        Some(role) if roles.contains(&role) => Ok(()),
        Some(_) => Err(ApiError::forbidden()),
        None => Err(ApiError::not_a_member()),
    }
}

fn require_admin(principal: &Principal) -> ApiResult<()> {
    if principal.platform_role.as_deref() == Some(ROLE_PLATFORM_ADMIN) {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}

/// Wedding-project role of the caller: `owner`, `partner` or `family`,
/// mirroring planning.rs membership resolution (feature #16).
async fn project_role(state: &AppState, project_id: Uuid, user_id: Uuid) -> ApiResult<String> {
    let project = state
        .store
        .planning_entity("wedding_projects", project_id)
        .await?
        .filter(|entity| !b(&entity.payload, "deleted"))
        .ok_or_else(ApiError::not_found)?;
    if uuid_of(&project.payload, "ownerUserId") == Some(user_id) {
        return Ok("owner".to_owned());
    }
    let members = state
        .store
        .planning_entities("project_members", project_id)
        .await?;
    members
        .iter()
        .find(|entity| {
            uuid_of(&entity.payload, "userId") == Some(user_id)
                && s(&entity.payload, "status").unwrap_or("active") == "active"
        })
        .map(|entity| s(&entity.payload, "role").unwrap_or("family").to_owned())
        .ok_or_else(ApiError::not_a_member)
}

async fn require_project_editor(
    state: &AppState,
    project_id: Uuid,
    user_id: Uuid,
) -> ApiResult<String> {
    let role = project_role(state, project_id, user_id).await?;
    if role == "owner" || role == "partner" {
        Ok(role)
    } else {
        Err(ApiError::forbidden())
    }
}

// ---------------------------------------------------------------------------
// Views
// ---------------------------------------------------------------------------

/// Published-review aggregates per organization: (rating sum, count).
/// Demo/unreviewed vendors honestly report 0 / 0.
async fn rating_map(state: &AppState) -> ApiResult<HashMap<Uuid, (i64, i64)>> {
    let mut map: HashMap<Uuid, (i64, i64)> = HashMap::new();
    for review in all(state, REVIEWS).await? {
        if s(&review.payload, "status") != Some("published") || b(&review.payload, "hidden") {
            continue;
        }
        if let Some(org_id) = review.scope_id {
            let entry = map.entry(org_id).or_insert((0, 0));
            entry.0 += i(&review.payload, "rating");
            entry.1 += 1;
        }
    }
    Ok(map)
}

fn rating_average(sum: i64, count: i64) -> f64 {
    if count <= 0 {
        return 0.0;
    }
    let sum = f64::from(i32::try_from(sum).unwrap_or(i32::MAX));
    let count = f64::from(i32::try_from(count).unwrap_or(i32::MAX));
    (sum / count * 10.0).round() / 10.0
}

/// Lowest active package price per organization.
async fn price_map(state: &AppState) -> ApiResult<HashMap<Uuid, i64>> {
    let mut map: HashMap<Uuid, i64> = HashMap::new();
    for package in all(state, SERVICE_PACKAGES).await? {
        if !b(&package.payload, "active") {
            continue;
        }
        let price = i(&package.payload, "priceFromVnd");
        if price <= 0 {
            continue;
        }
        if let Some(org_id) = package.scope_id {
            map.entry(org_id)
                .and_modify(|current| *current = (*current).min(price))
                .or_insert(price);
        }
    }
    Ok(map)
}

fn vendor_price_from(profile: &MarketplaceEntity, prices: &HashMap<Uuid, i64>) -> i64 {
    profile
        .scope_id
        .and_then(|org_id| prices.get(&org_id).copied())
        .unwrap_or_else(|| i(&profile.payload, "priceFromVnd"))
}

fn is_public_vendor(profile: &MarketplaceEntity) -> bool {
    b(&profile.payload, "published")
        && s(&profile.payload, "status") == Some("verified")
        && !b(&profile.payload, "hidden")
}

fn vendor_card(
    profile: &MarketplaceEntity,
    ratings: &HashMap<Uuid, (i64, i64)>,
    prices: &HashMap<Uuid, i64>,
) -> Value {
    let payload = &profile.payload;
    let (sum, count) = profile
        .scope_id
        .and_then(|org_id| ratings.get(&org_id).copied())
        .unwrap_or((0, 0));
    json!({
        "id": profile.id,
        "organizationId": profile.scope_id,
        "slug": s(payload, "slug").unwrap_or_default(),
        "name": s(payload, "name").unwrap_or_default(),
        "intro": s(payload, "intro").unwrap_or_default(),
        "categories": str_arr(payload, "categories"),
        "province": s(payload, "province").unwrap_or_default(),
        "district": s(payload, "district").unwrap_or_default(),
        "serviceAreas": str_arr(payload, "serviceAreas"),
        "styles": str_arr(payload, "styles"),
        "priceFromVnd": vendor_price_from(profile, prices),
        "ratingAverage": rating_average(sum, count),
        "ratingCount": count,
        "verified": s(payload, "status") == Some("verified"),
        "featured": b(payload, "featured"),
        "isDemo": b(payload, "isDemo"),
        "availabilityEnabled": b(payload, "availabilityEnabled"),
        "coverUrl": payload.get("coverUrl").cloned().unwrap_or(Value::Null),
    })
}

/// Full vendor profile (own/admin view): card fields plus storefront
/// detail and workflow state.
fn vendor_profile_view(
    profile: &MarketplaceEntity,
    ratings: &HashMap<Uuid, (i64, i64)>,
    prices: &HashMap<Uuid, i64>,
) -> Value {
    let mut view = vendor_card(profile, ratings, prices);
    let payload = &profile.payload;
    set(
        &mut view,
        "description",
        json!(s(payload, "description").unwrap_or_default()),
    );
    set(
        &mut view,
        "address",
        json!(s(payload, "address").unwrap_or_default()),
    );
    set(
        &mut view,
        "openingHours",
        json!(s(payload, "openingHours").unwrap_or_default()),
    );
    set(
        &mut view,
        "cancellationSummary",
        json!(s(payload, "cancellationSummary").unwrap_or_default()),
    );
    set(
        &mut view,
        "portfolio",
        payload
            .get("portfolio")
            .cloned()
            .unwrap_or_else(|| json!([])),
    );
    set(
        &mut view,
        "unavailableDates",
        json!(str_arr(payload, "unavailableDates")),
    );
    set(
        &mut view,
        "status",
        json!(s(payload, "status").unwrap_or("draft")),
    );
    set(&mut view, "published", json!(b(payload, "published")));
    set(&mut view, "hidden", json!(b(payload, "hidden")));
    set(
        &mut view,
        "verificationNote",
        payload
            .get("verificationNote")
            .cloned()
            .unwrap_or(Value::Null),
    );
    view
}

async fn public_vendors(state: &AppState) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(all(state, VENDOR_PROFILES)
        .await?
        .into_iter()
        .filter(is_public_vendor)
        .collect())
}

async fn vendor_profile_of_org(
    state: &AppState,
    organization_id: Uuid,
) -> ApiResult<Option<MarketplaceEntity>> {
    Ok(all(state, VENDOR_PROFILES)
        .await?
        .into_iter()
        .find(|profile| profile.scope_id == Some(organization_id)))
}

async fn public_vendor_by_slug(state: &AppState, slug: &str) -> ApiResult<MarketplaceEntity> {
    public_vendors(state)
        .await?
        .into_iter()
        .find(|profile| s(&profile.payload, "slug") == Some(slug))
        .ok_or_else(ApiError::not_found)
}

fn package_view(package: &MarketplaceEntity) -> Value {
    let payload = &package.payload;
    json!({
        "id": package.id,
        "organizationId": package.scope_id,
        "name": s(payload, "name").unwrap_or_default(),
        "category": s(payload, "category").unwrap_or_default(),
        "priceFromVnd": i(payload, "priceFromVnd"),
        "priceToVnd": payload.get("priceToVnd").cloned().unwrap_or(Value::Null),
        "unit": s(payload, "unit").unwrap_or_default(),
        "includes": str_arr(payload, "includes"),
        "excludes": str_arr(payload, "excludes"),
        "surcharges": payload.get("surcharges").cloned().unwrap_or_else(|| json!([])),
        "active": b(payload, "active"),
        "status": if b(payload, "active") { "active" } else { "inactive" },
    })
}

fn is_public_freelancer(profile: &MarketplaceEntity) -> bool {
    b(&profile.payload, "published")
        && s(&profile.payload, "status") == Some("verified")
        && !b(&profile.payload, "hidden")
}

fn freelancer_view(profile: &MarketplaceEntity) -> Value {
    let payload = &profile.payload;
    json!({
        "id": profile.id,
        "userId": profile.scope_id,
        "slug": s(payload, "slug").unwrap_or_default(),
        "name": s(payload, "name").unwrap_or_default(),
        "role": s(payload, "role").unwrap_or_default(),
        "intro": s(payload, "intro").unwrap_or_default(),
        "description": s(payload, "description").unwrap_or_default(),
        "province": s(payload, "province").unwrap_or_default(),
        "district": s(payload, "district").unwrap_or_default(),
        "serviceAreas": str_arr(payload, "serviceAreas"),
        "styles": str_arr(payload, "styles"),
        "priceFromVnd": i(payload, "priceFromVnd"),
        "experienceYears": i(payload, "experienceYears"),
        "ratingAverage": 0.0,
        "ratingCount": 0,
        "verified": s(payload, "status") == Some("verified"),
        "featured": b(payload, "featured"),
        "isDemo": b(payload, "isDemo"),
        "availabilityEnabled": b(payload, "availabilityEnabled"),
        "unavailableDates": str_arr(payload, "unavailableDates"),
        "portfolio": payload.get("portfolio").cloned().unwrap_or_else(|| json!([])),
        "coverUrl": payload.get("coverUrl").cloned().unwrap_or(Value::Null),
        "status": s(payload, "status").unwrap_or("draft"),
        "published": b(payload, "published"),
    })
}

fn guide_view(guide: &MarketplaceEntity, with_body: bool) -> Value {
    let payload = &guide.payload;
    let mut view = json!({
        "id": guide.id,
        "slug": s(payload, "slug").unwrap_or_default(),
        "title": s(payload, "title").unwrap_or_default(),
        "excerpt": s(payload, "excerpt").unwrap_or_default(),
        "category": s(payload, "category").unwrap_or_default(),
        "region": s(payload, "region").unwrap_or_default(),
        "tags": str_arr(payload, "tags"),
        "status": s(payload, "status").unwrap_or("draft"),
        "publishedAt": payload.get("publishedAt").cloned().unwrap_or(Value::Null),
        "coverUrl": payload.get("coverUrl").cloned().unwrap_or(Value::Null),
        "isDemo": b(payload, "isDemo"),
    });
    if with_body {
        set(
            &mut view,
            "body",
            json!(s(payload, "body").unwrap_or_default()),
        );
    }
    view
}

fn is_public_guide(guide: &MarketplaceEntity) -> bool {
    s(&guide.payload, "status") == Some("published") && !b(&guide.payload, "hidden")
}

fn coupon_view(coupon: &MarketplaceEntity) -> Value {
    let payload = &coupon.payload;
    json!({
        "id": coupon.id,
        "organizationId": coupon.scope_id,
        "code": s(payload, "code").unwrap_or_default(),
        "title": s(payload, "title").unwrap_or_default(),
        "kind": s(payload, "kind").unwrap_or("standard"),
        "discountType": s(payload, "discountType").unwrap_or("percent"),
        "discountValue": i(payload, "discountValue"),
        "maxDiscountVnd": payload.get("maxDiscountVnd").cloned().unwrap_or(Value::Null),
        "minAmountVnd": i(payload, "minAmountVnd"),
        "validFrom": payload.get("validFrom").cloned().unwrap_or(Value::Null),
        "validUntil": payload.get("validUntil").cloned().unwrap_or(Value::Null),
        "eventDateFrom": payload.get("eventDateFrom").cloned().unwrap_or(Value::Null),
        "eventDateTo": payload.get("eventDateTo").cloned().unwrap_or(Value::Null),
        "weekdays": payload.get("weekdays").cloned().unwrap_or_else(|| json!([])),
        "categories": str_arr(payload, "categories"),
        "provinces": str_arr(payload, "provinces"),
        "usageLimit": payload.get("usageLimit").cloned().unwrap_or(Value::Null),
        "perUserLimit": payload.get("perUserLimit").cloned().unwrap_or(Value::Null),
        "usedCount": i(payload, "usedCount"),
        "costBearer": s(payload, "costBearer").unwrap_or("vendor"),
        "active": b(payload, "active"),
        "isDemo": b(payload, "isDemo"),
    })
}

fn review_view(review: &MarketplaceEntity) -> Value {
    let payload = &review.payload;
    json!({
        "id": review.id,
        "organizationId": review.scope_id,
        "bookingId": payload.get("bookingId").cloned().unwrap_or(Value::Null),
        "rating": i(payload, "rating"),
        "body": s(payload, "body").unwrap_or_default(),
        "authorName": s(payload, "authorName").unwrap_or_default(),
        "status": s(payload, "status").unwrap_or("pending_moderation"),
        "reply": payload.get("reply").cloned().unwrap_or(Value::Null),
        "createdAt": review.created_at,
    })
}

async fn combo_view(state: &AppState, combo: &MarketplaceEntity) -> ApiResult<Value> {
    let payload = &combo.payload;
    let profiles = all(state, VENDOR_PROFILES).await?;
    let mut members = Vec::new();
    for member_id in arr(payload, "memberOrganizationIds") {
        let Some(org_id) = member_id.as_str().and_then(|raw| Uuid::parse_str(raw).ok()) else {
            continue;
        };
        let profile = profiles.iter().find(|p| p.scope_id == Some(org_id));
        let (name, slug) = match profile {
            Some(profile) => (
                s(&profile.payload, "name").unwrap_or_default().to_owned(),
                s(&profile.payload, "slug").unwrap_or_default().to_owned(),
            ),
            None => match state.store.organization_by_id(org_id).await? {
                Some(org) => (org.name, org.slug),
                None => (String::new(), String::new()),
            },
        };
        members.push(json!({
            "organizationId": org_id,
            "name": name,
            "slug": slug,
        }));
    }
    Ok(json!({
        "id": combo.id,
        "organizationId": combo.scope_id,
        "title": s(payload, "title").unwrap_or_default(),
        "description": s(payload, "description").unwrap_or_default(),
        "category": s(payload, "category").unwrap_or_default(),
        "memberOrganizationIds": payload.get("memberOrganizationIds").cloned().unwrap_or_else(|| json!([])),
        "members": members,
        "priceFromVnd": i(payload, "priceFromVnd"),
        "revenueShares": payload.get("revenueShares").cloned().unwrap_or_else(|| json!([])),
        "status": s(payload, "status").unwrap_or("pending_members"),
        "isDemo": b(payload, "isDemo"),
        "createdAt": combo.created_at,
    }))
}

fn request_view(request: &MarketplaceEntity, include_phone: bool) -> Value {
    let payload = &request.payload;
    json!({
        "id": request.id,
        "weddingProjectId": request.scope_id,
        "coupleUserId": payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
        "coupleName": s(payload, "coupleName").unwrap_or_default(),
        "category": s(payload, "category").unwrap_or_default(),
        "eventDate": payload.get("eventDate").cloned().unwrap_or(Value::Null),
        "province": s(payload, "province").unwrap_or_default(),
        "venue": s(payload, "venue").unwrap_or_default(),
        "guestCount": i(payload, "guestCount"),
        "budgetMinVnd": i(payload, "budgetMinVnd"),
        "budgetMaxVnd": i(payload, "budgetMaxVnd"),
        "needs": s(payload, "needs").unwrap_or_default(),
        "sharePhone": b(payload, "sharePhone"),
        // The phone leaves the couple's scope only with explicit consent.
        "phone": if include_phone && b(payload, "sharePhone") {
            payload.get("couplePhone").cloned().unwrap_or(Value::Null)
        } else {
            Value::Null
        },
        "status": s(payload, "status").unwrap_or("open"),
        "createdAt": request.created_at,
    })
}

async fn lead_view(state: &AppState, lead: &MarketplaceEntity) -> ApiResult<Value> {
    let request = match uuid_of(&lead.payload, "requestId") {
        Some(request_id) => {
            state
                .store
                .marketplace_entity(QUOTE_REQUESTS, request_id)
                .await?
        }
        None => None,
    };
    let vendor_name = match lead.scope_id {
        Some(org_id) => vendor_profile_of_org(state, org_id)
            .await?
            .map_or_else(String::new, |profile| {
                s(&profile.payload, "name").unwrap_or_default().to_owned()
            }),
        None => String::new(),
    };
    Ok(json!({
        "id": lead.id,
        "requestId": lead.payload.get("requestId").cloned().unwrap_or(Value::Null),
        "organizationId": lead.scope_id,
        "vendorName": vendor_name,
        "status": s(&lead.payload, "status").unwrap_or("new"),
        "createdAt": lead.created_at,
        "respondedAt": lead.payload.get("respondedAt").cloned().unwrap_or(Value::Null),
        "request": request.as_ref().map(|r| request_view(r, true)),
    }))
}

fn quote_view(quote: &MarketplaceEntity) -> Value {
    let payload = &quote.payload;
    json!({
        "id": quote.id,
        "leadId": payload.get("leadId").cloned().unwrap_or(Value::Null),
        "requestId": payload.get("requestId").cloned().unwrap_or(Value::Null),
        "organizationId": quote.scope_id,
        "vendorName": s(payload, "vendorName").unwrap_or_default(),
        "version": i(payload, "version"),
        "status": s(payload, "status").unwrap_or("active"),
        "validUntil": payload.get("validUntil").cloned().unwrap_or(Value::Null),
        "lineItems": payload.get("lineItems").cloned().unwrap_or_else(|| json!([])),
        "subtotalVnd": i(payload, "subtotalVnd"),
        "vatIncluded": b(payload, "vatIncluded"),
        "vatRatePercent": payload.get("vatRatePercent").cloned().unwrap_or(Value::Null),
        "vatAmountVnd": i(payload, "vatAmountVnd"),
        "totalVnd": i(payload, "totalVnd"),
        "terms": s(payload, "terms").unwrap_or_default(),
        "excludes": str_arr(payload, "excludes"),
        "createdAt": quote.created_at,
    })
}

// ---------------------------------------------------------------------------
// Demo catalogue seed (isDemo=true, no invented ratings/stats)
// ---------------------------------------------------------------------------

type DemoVendor<'a> = (
    u128,
    &'a str,
    &'a str,
    &'a str,
    &'a [&'a str],
    &'a str,
    &'a str,
    &'a [&'a str],
    i64,
    bool,
    &'a str,
);
type DemoFreelancer<'a> = (
    u128,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a [&'a str],
    i64,
    i64,
    &'a str,
);
type DemoGuide<'a> = (
    u128,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a [&'a str],
);

fn demo_id(n: u128) -> Uuid {
    // Fixed ids make seeding idempotent across restarts and stores.
    Uuid::from_u128(0x7765_6464_696e_6700_0000_0000_0000_0000 + n)
}

/// Seed demo vendors/freelancers/guides so the marketplace is explorable
/// before real vendors onboard. Assumed default: seed outside production
/// (or when `SEED_DEMO_DATA=true`); every row is labelled `isDemo=true` and
/// ratings stay 0 until real reviews exist. Failures only log a warning —
/// public reads must never break because demo seeding hiccuped.
async fn ensure_demo_seed(state: &AppState) {
    if state.config.app_env == "production" && !state.config.seed_demo_data {
        return;
    }
    if let Err(error) = seed_demo_catalogue(state).await {
        tracing::warn!(%error, "demo catalogue seed failed");
    }
}

async fn seed_demo_catalogue(state: &AppState) -> ApiResult<()> {
    if state
        .store
        .marketplace_entity(VENDOR_PROFILES, demo_id(201))
        .await?
        .is_some()
    {
        return Ok(());
    }
    let now = Utc::now();
    // Disabled demo owner: catalogue rows need an organization, but nobody
    // can sign in as the demo vendor.
    let owner_id = demo_id(100);
    if state.store.user_by_id(owner_id).await?.is_none() {
        let _ = state
            .store
            .create_user(User {
                id: owner_id,
                email: Some("demo-vendor@weddinghub.local".to_owned()),
                phone: None,
                password_hash: "demo-disabled-no-login".to_owned(),
                display_name: "Tài khoản demo Wedding Hub".to_owned(),
                email_verified_at: None,
                phone_verified_at: None,
                platform_role: None,
                status: "disabled".to_owned(),
                created_at: now,
            })
            .await;
    }

    // (org n, slug, name, kind, categories, province, district, styles,
    //  priceFromVnd, featured, intro)
    let vendors: &[DemoVendor<'_>] = &[
        (
            101,
            "demo-studio-anh-sang",
            "Studio Ánh Sáng (demo)",
            "studio",
            &["studio", "photo-video"],
            "Hà Nội",
            "Cầu Giấy",
            &["hàn quốc", "tối giản"],
            12_000_000,
            true,
            "Hồ sơ demo: studio chụp ảnh cưới phong cách Hàn Quốc, chụp ngoại cảnh và phóng sự ngày cưới.",
        ),
        (
            102,
            "demo-sanh-tiec-hoang-gia",
            "Sảnh Tiệc Hoàng Gia (demo)",
            "venue",
            &["venue", "catering"],
            "TP. Hồ Chí Minh",
            "Quận 1",
            &["sang trọng", "cổ điển"],
            180_000_000,
            true,
            "Hồ sơ demo: sảnh tiệc trung tâm, thực đơn tiệc cưới và đội ngũ điều phối sự kiện.",
        ),
        (
            103,
            "demo-makeup-lan-anh",
            "Makeup Lan Anh (demo)",
            "makeup",
            &["makeup"],
            "Đà Nẵng",
            "Hải Châu",
            &["tự nhiên", "hàn quốc"],
            3_500_000,
            false,
            "Hồ sơ demo: trang điểm cô dâu tông tự nhiên, làm tóc và dặm lại trong ngày cưới.",
        ),
        (
            104,
            "demo-decor-phuong-nam",
            "Decor Phương Nam (demo)",
            "planner",
            &["decor-planner", "flowers"],
            "Hà Nội",
            "Đống Đa",
            &["rustic", "tối giản"],
            25_000_000,
            false,
            "Hồ sơ demo: trang trí gia tiên, sân khấu và hoa tươi theo concept riêng của cặp đôi.",
        ),
        (
            105,
            "demo-vay-cuoi-ngoc-trai",
            "Váy Cưới Ngọc Trai (demo)",
            "other",
            &["bridal-dress"],
            "TP. Hồ Chí Minh",
            "Quận 3",
            &["cổ điển", "sang trọng"],
            8_000_000,
            false,
            "Hồ sơ demo: cho thuê và may đo váy cưới, áo dài ăn hỏi, vest chú rể.",
        ),
        (
            106,
            "demo-quay-phim-ky-uc",
            "Quay Phim Ký Ức (demo)",
            "studio",
            &["photo-video"],
            "Bắc Ninh",
            "Từ Sơn",
            &["phóng sự", "tự nhiên"],
            10_000_000,
            false,
            "Hồ sơ demo: quay phim phóng sự cưới, dựng highlight và phim dài giao trong 14 ngày.",
        ),
    ];
    for (n, slug, name, kind, categories, province, district, styles, price, featured, intro) in
        vendors
    {
        let org_id = demo_id(*n);
        if state.store.organization_by_id(org_id).await?.is_none() {
            let created = state
                .store
                .create_organization(Organization {
                    id: org_id,
                    name: (*name).to_owned(),
                    slug: (*slug).to_owned(),
                    kind: (*kind).to_owned(),
                    status: "active".to_owned(),
                    created_by: owner_id,
                    created_at: now,
                })
                .await;
            if created.is_err() && state.store.organization_by_id(org_id).await?.is_none() {
                continue;
            }
        }
        create_entity_with_id(
            state,
            VENDOR_PROFILES,
            demo_id(n + 100),
            Some(org_id),
            json!({
                "organizationId": org_id,
                "slug": slug,
                "name": name,
                "intro": intro,
                "description": format!("{intro} Đây là dữ liệu demo để khám phá Wedding Hub, không phải nhà cung cấp thật."),
                "address": format!("{district}, {province} (địa chỉ demo)"),
                "province": province,
                "district": district,
                "serviceAreas": [province],
                "categories": categories,
                "styles": styles,
                "openingHours": "08:00-20:00 hằng ngày (demo)",
                "cancellationSummary": "Điều khoản hủy demo: thỏa thuận chi tiết ghi trong hợp đồng.",
                "portfolio": [],
                "coverUrl": null,
                "availabilityEnabled": true,
                "unavailableDates": [],
                "priceFromVnd": price,
                "status": "verified",
                "published": true,
                "featured": featured,
                "hidden": false,
                "isDemo": true,
            }),
        )
        .await?;
        create_entity_with_id(
            state,
            SERVICE_PACKAGES,
            demo_id(n + 200),
            Some(org_id),
            json!({
                "organizationId": org_id,
                "name": format!("Gói cơ bản (demo) — {name}"),
                "category": categories.first().copied().unwrap_or("other"),
                "priceFromVnd": price,
                "priceToVnd": null,
                "unit": "gói",
                "includes": ["Hạng mục demo 1", "Hạng mục demo 2"],
                "excludes": ["Chi phí phát sinh ngoài gói (demo)"],
                "surcharges": [{ "label": "Di chuyển ngoài khu vực", "note": "Báo giá theo khoảng cách (demo)" }],
                "active": true,
                "isDemo": true,
            }),
        )
        .await?;
    }

    // (user n, slug, name, role, province, styles, price, years, intro)
    let freelancers: &[DemoFreelancer<'_>] = &[
        (
            401,
            "demo-photographer-minh",
            "Minh Nguyễn (demo)",
            "photographer",
            "Hà Nội",
            &["phóng sự", "tự nhiên"],
            6_000_000,
            6,
            "Hồ sơ demo: nhiếp ảnh gia phóng sự cưới, chụp lễ gia tiên và tiệc.",
        ),
        (
            402,
            "demo-makeup-thao",
            "Thảo Trần (demo)",
            "makeup",
            "TP. Hồ Chí Minh",
            &["hàn quốc", "tự nhiên"],
            2_500_000,
            4,
            "Hồ sơ demo: chuyên viên trang điểm cô dâu và mẹ hai bên.",
        ),
        (
            403,
            "demo-mc-hoang",
            "MC Hoàng Anh (demo)",
            "mc",
            "Đà Nẵng",
            &["sang trọng"],
            4_000_000,
            8,
            "Hồ sơ demo: MC dẫn lễ cưới song ngữ Việt - Anh.",
        ),
        (
            404,
            "demo-be-trap-sao-mai",
            "Đội Bê Tráp Sao Mai (demo)",
            "be_trap",
            "Bắc Ninh",
            &["truyền thống"],
            3_000_000,
            3,
            "Hồ sơ demo: đội bê tráp nam nữ đồng phục áo dài, hỗ trợ lễ ăn hỏi.",
        ),
    ];
    for (n, slug, name, role, province, styles, price, years, intro) in freelancers {
        let user_id = demo_id(*n);
        if state.store.user_by_id(user_id).await?.is_none() {
            let _ = state
                .store
                .create_user(User {
                    id: user_id,
                    email: Some(format!("{slug}@weddinghub.local")),
                    phone: None,
                    password_hash: "demo-disabled-no-login".to_owned(),
                    display_name: (*name).to_owned(),
                    email_verified_at: None,
                    phone_verified_at: None,
                    platform_role: None,
                    status: "disabled".to_owned(),
                    created_at: now,
                })
                .await;
        }
        create_entity_with_id(
            state,
            FREELANCER_PROFILES,
            demo_id(n + 100),
            Some(user_id),
            json!({
                "userId": user_id,
                "slug": slug,
                "name": name,
                "role": role,
                "intro": intro,
                "description": format!("{intro} Đây là dữ liệu demo, không phải nhân sự thật."),
                "province": province,
                "styles": styles,
                "priceFromVnd": price,
                "experienceYears": years,
                "portfolio": [],
                "coverUrl": null,
                "availabilityEnabled": true,
                "unavailableDates": [],
                "status": "verified",
                "published": true,
                "featured": false,
                "hidden": false,
                "isDemo": true,
            }),
        )
        .await?;
    }

    let guides: &[DemoGuide<'_>] = &[
        (
            601,
            "demo-chuan-bi-le-an-hoi-mien-bac",
            "Chuẩn bị lễ ăn hỏi miền Bắc (demo)",
            "studio",
            "Miền Bắc",
            "Bài viết demo: các bước chuẩn bị tráp lễ, đội bê tráp và lịch trình lễ ăn hỏi theo phong tục miền Bắc.",
            &["ăn hỏi", "tráp lễ", "miền bắc"],
        ),
        (
            602,
            "demo-chon-studio-chup-anh-cuoi",
            "Cách chọn studio chụp ảnh cưới (demo)",
            "studio",
            "Toàn quốc",
            "Bài viết demo: tiêu chí so sánh gói chụp, album, file gốc và điều khoản phát sinh khi chọn studio.",
            &["studio", "ảnh cưới"],
        ),
        (
            603,
            "demo-dat-sanh-tiec-cuoi",
            "Đặt sảnh tiệc cưới không bị phát sinh (demo)",
            "venue",
            "Miền Nam",
            "Bài viết demo: đọc báo giá sảnh tiệc, phí phục vụ, VAT và các khoản thường bị tính thêm.",
            &["nhà hàng", "sảnh tiệc", "ngân sách"],
        ),
        (
            604,
            "demo-trang-diem-co-dau",
            "Trang điểm cô dâu: thử makeup trước ngày cưới (demo)",
            "makeup",
            "Toàn quốc",
            "Bài viết demo: vì sao nên thử trang điểm, chuẩn bị da và chốt tông makeup theo váy cưới.",
            &["makeup", "cô dâu"],
        ),
    ];
    for (n, slug, title, category, region, excerpt, tags) in guides {
        create_entity_with_id(
            state,
            GUIDES,
            demo_id(*n),
            None,
            json!({
                "slug": slug,
                "title": title,
                "excerpt": excerpt,
                "body": format!("{excerpt}\n\nNội dung demo do Wedding Hub biên soạn để minh họa cẩm nang cưới. Bài viết thật sẽ được đội ngũ nội dung cập nhật sau."),
                "category": category,
                "region": region,
                "tags": tags,
                "status": "published",
                "publishedAt": now,
                "hidden": false,
                "isDemo": true,
            }),
        )
        .await?;
    }

    // Demo coupons: one empty-slot offer (weekday venue discount) and one
    // standard studio coupon, both clearly labelled demo.
    create_entity_with_id(
        state,
        COUPONS,
        demo_id(701),
        Some(demo_id(102)),
        json!({
            "organizationId": demo_id(102),
            "code": "DEMO-LICH-TRONG",
            "title": "Ưu đãi lịch trống ngày thường (demo)",
            "kind": "empty_slot",
            "discountType": "percent",
            "discountValue": 15,
            "maxDiscountVnd": 30_000_000,
            "minAmountVnd": 100_000_000,
            "validFrom": "2026-01-01",
            "validUntil": "2027-12-31",
            "eventDateFrom": "2026-01-01",
            "eventDateTo": "2027-12-31",
            "weekdays": [1, 2, 3, 4],
            "categories": ["venue"],
            "provinces": ["TP. Hồ Chí Minh"],
            "usageLimit": null,
            "perUserLimit": 1,
            "usedCount": 0,
            "costBearer": "vendor",
            "active": true,
            "isDemo": true,
        }),
    )
    .await?;
    create_entity_with_id(
        state,
        COUPONS,
        demo_id(702),
        Some(demo_id(101)),
        json!({
            "organizationId": demo_id(101),
            "code": "DEMO-STUDIO10",
            "title": "Giảm 10% gói chụp demo",
            "kind": "standard",
            "discountType": "percent",
            "discountValue": 10,
            "maxDiscountVnd": 3_000_000,
            "minAmountVnd": 10_000_000,
            "validFrom": "2026-01-01",
            "validUntil": "2027-12-31",
            "eventDateFrom": null,
            "eventDateTo": null,
            "weekdays": [],
            "categories": ["studio"],
            "provinces": [],
            "usageLimit": null,
            "perUserLimit": 1,
            "usedCount": 0,
            "costBearer": "vendor",
            "active": true,
            "isDemo": true,
        }),
    )
    .await?;

    // Demo combo of three verified demo vendors.
    create_entity_with_id(
        state,
        VENDOR_COMBOS,
        demo_id(801),
        Some(demo_id(101)),
        json!({
            "organizationId": demo_id(101),
            "title": "Combo studio + makeup + váy cưới (demo)",
            "description": "Gói liên kết demo của ba nhà cung cấp demo; giá và chia doanh thu chỉ để minh họa.",
            "category": "studio",
            "memberOrganizationIds": [demo_id(101), demo_id(103), demo_id(105)],
            "priceFromVnd": 22_000_000,
            "revenueShares": [
                { "organizationId": demo_id(101), "percent": 50 },
                { "organizationId": demo_id(103), "percent": 20 },
                { "organizationId": demo_id(105), "percent": 30 },
            ],
            "status": "published",
            "isDemo": true,
        }),
    )
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Public catalogue: vendors (#35, #37, #38)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VendorQuery {
    category: Option<String>,
    province: Option<String>,
    district: Option<String>,
    date: Option<String>,
    budget_max: Option<i64>,
    style: Option<String>,
    min_rating: Option<f64>,
    q: Option<String>,
    sort: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

fn vendor_matches(
    profile: &MarketplaceEntity,
    query: &VendorQuery,
    ratings: &HashMap<Uuid, (i64, i64)>,
    prices: &HashMap<Uuid, i64>,
) -> bool {
    let payload = &profile.payload;
    if let Some(category) = &query.category {
        if !norm_contains(&str_arr(payload, "categories"), category) {
            return false;
        }
    }
    if let Some(province) = &query.province {
        let in_province = norm_eq(s(payload, "province").unwrap_or_default(), province)
            || norm_contains(&str_arr(payload, "serviceAreas"), province);
        if !in_province {
            return false;
        }
    }
    if let Some(district) = &query.district {
        if !norm_eq(s(payload, "district").unwrap_or_default(), district) {
            return false;
        }
    }
    if let Some(date) = &query.date {
        // Date filtering only applies to vendors who enabled availability
        // (feature #37); the date must not be in their unavailable list.
        if !b(payload, "availabilityEnabled")
            || str_arr(payload, "unavailableDates")
                .iter()
                .any(|unavailable| unavailable == date)
        {
            return false;
        }
    }
    if let Some(budget_max) = query.budget_max {
        let price = vendor_price_from(profile, prices);
        if price <= 0 || price > budget_max {
            return false;
        }
    }
    if let Some(style) = &query.style {
        if !norm_contains(&str_arr(payload, "styles"), style) {
            return false;
        }
    }
    if let Some(min_rating) = query.min_rating {
        let (sum, count) = profile
            .scope_id
            .and_then(|org_id| ratings.get(&org_id).copied())
            .unwrap_or((0, 0));
        if count == 0 || rating_average(sum, count) < min_rating {
            return false;
        }
    }
    if let Some(q) = &query.q {
        let needle = norm(q);
        if !needle.is_empty() {
            let haystack = norm(&format!(
                "{} {} {} {} {} {}",
                s(payload, "name").unwrap_or_default(),
                s(payload, "intro").unwrap_or_default(),
                s(payload, "province").unwrap_or_default(),
                s(payload, "district").unwrap_or_default(),
                str_arr(payload, "categories").join(" "),
                str_arr(payload, "styles").join(" "),
            ));
            if !haystack.contains(&needle) {
                return false;
            }
        }
    }
    true
}

fn sort_vendor_cards(cards: &mut [Value], sort: Option<&str>) {
    let price = |card: &Value| i(card, "priceFromVnd");
    let rating = |card: &Value| {
        card.get("ratingAverage")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    };
    match sort.unwrap_or("recommended") {
        "price_asc" => cards.sort_by(|a, b| {
            (price(a) <= 0, price(a))
                .cmp(&(price(b) <= 0, price(b)))
                .then_with(|| s(a, "name").cmp(&s(b, "name")))
        }),
        "price_desc" => cards.sort_by(|a, b| {
            (price(a) <= 0)
                .cmp(&(price(b) <= 0))
                .then_with(|| price(b).cmp(&price(a)))
                .then_with(|| s(a, "name").cmp(&s(b, "name")))
        }),
        "rating" => cards.sort_by(|a, b| {
            rating(b)
                .total_cmp(&rating(a))
                .then_with(|| i(b, "ratingCount").cmp(&i(a, "ratingCount")))
                .then_with(|| s(a, "name").cmp(&s(b, "name")))
        }),
        // Recommended: rating, review count, then price. Featured is a
        // label only and never boosts ranking silently (feature #49).
        _ => cards.sort_by(|a, b| {
            rating(b)
                .total_cmp(&rating(a))
                .then_with(|| i(b, "ratingCount").cmp(&i(a, "ratingCount")))
                .then_with(|| (price(a) <= 0, price(a)).cmp(&(price(b) <= 0, price(b))))
                .then_with(|| s(a, "name").cmp(&s(b, "name")))
        }),
    }
}

async fn list_vendors(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<VendorQuery>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let mut cards: Vec<Value> = public_vendors(&state)
        .await?
        .iter()
        .filter(|profile| vendor_matches(profile, &query, &ratings, &prices))
        .map(|profile| vendor_card(profile, &ratings, &prices))
        .collect();
    sort_vendor_cards(&mut cards, query.sort.as_deref());
    Ok(ok(&request_id.0, paged(cards, query.page, query.page_size)))
}

async fn active_packages_of(
    state: &AppState,
    organization_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(all(state, SERVICE_PACKAGES)
        .await?
        .into_iter()
        .filter(|package| {
            package.scope_id == Some(organization_id) && b(&package.payload, "active")
        })
        .collect())
}

fn coupon_is_current(coupon: &MarketplaceEntity, today: NaiveDate) -> bool {
    if !b(&coupon.payload, "active") {
        return false;
    }
    if let Some(from) = parse_date(s(&coupon.payload, "validFrom")) {
        if today < from {
            return false;
        }
    }
    if let Some(until) = parse_date(s(&coupon.payload, "validUntil")) {
        if today > until {
            return false;
        }
    }
    true
}

async fn published_reviews_of(
    state: &AppState,
    organization_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    let mut reviews: Vec<_> = all(state, REVIEWS)
        .await?
        .into_iter()
        .filter(|review| {
            review.scope_id == Some(organization_id)
                && s(&review.payload, "status") == Some("published")
                && !b(&review.payload, "hidden")
        })
        .collect();
    reviews.sort_by_key(|review| std::cmp::Reverse(review.created_at));
    Ok(reviews)
}

async fn vendor_detail(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(slug): Path<String>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let profile = public_vendor_by_slug(&state, &slug).await?;
    let organization_id = profile.scope_id.ok_or_else(ApiError::not_found)?;
    // Profile-view analytics event feeding the lead report (#50).
    let _ = create_entity(
        &state,
        ANALYTICS_EVENTS,
        Some(organization_id),
        json!({ "type": "profile_view", "slug": slug }),
    )
    .await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let mut view = vendor_profile_view(&profile, &ratings, &prices);
    // Public detail drops workflow internals.
    if let Some(object) = view.as_object_mut() {
        object.remove("hidden");
        object.remove("verificationNote");
    }
    let packages: Vec<Value> = active_packages_of(&state, organization_id)
        .await?
        .iter()
        .map(package_view)
        .collect();
    let today = Utc::now().date_naive();
    let coupons: Vec<Value> = all(&state, COUPONS)
        .await?
        .iter()
        .filter(|coupon| {
            coupon.scope_id == Some(organization_id) && coupon_is_current(coupon, today)
        })
        .map(coupon_view)
        .collect();
    let reviews: Vec<Value> = published_reviews_of(&state, organization_id)
        .await?
        .iter()
        .map(review_view)
        .collect();
    set(&mut view, "packages", json!(packages));
    set(&mut view, "coupons", json!(coupons));
    set(&mut view, "reviews", json!(reviews));
    Ok(ok(&request_id.0, view))
}

async fn vendor_packages(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(slug): Path<String>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let profile = public_vendor_by_slug(&state, &slug).await?;
    let organization_id = profile.scope_id.ok_or_else(ApiError::not_found)?;
    let items: Vec<Value> = active_packages_of(&state, organization_id)
        .await?
        .iter()
        .map(package_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn vendor_reviews(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(slug): Path<String>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let profile = public_vendor_by_slug(&state, &slug).await?;
    let organization_id = profile.scope_id.ok_or_else(ApiError::not_found)?;
    let items: Vec<Value> = published_reviews_of(&state, organization_id)
        .await?
        .iter()
        .map(review_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

/// SEO landing page data for one category x province (feature #38).
/// Slugs match the reference taxonomy codes (`seed_data`) or the slugified
/// display names stored on profiles.
async fn category_province_page(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path((category_slug, province_slug)): Path<(String, String)>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let query = VendorQuery {
        category: Some(category_slug.clone()),
        province: Some(province_slug.clone()),
        district: None,
        date: None,
        budget_max: None,
        style: None,
        min_rating: None,
        q: None,
        sort: None,
        page: None,
        page_size: None,
    };
    let mut vendors: Vec<Value> = public_vendors(&state)
        .await?
        .iter()
        .filter(|profile| vendor_matches(profile, &query, &ratings, &prices))
        .map(|profile| vendor_card(profile, &ratings, &prices))
        .collect();
    sort_vendor_cards(&mut vendors, None);
    let guides: Vec<Value> = all(&state, GUIDES)
        .await?
        .iter()
        .filter(|guide| {
            is_public_guide(guide)
                && norm_eq(
                    s(&guide.payload, "category").unwrap_or_default(),
                    &category_slug,
                )
        })
        .map(|guide| guide_view(guide, false))
        .collect();
    let category_name = seed_data::service_categories()
        .into_iter()
        .find(|category| category.code == category_slug)
        .map_or_else(|| category_slug.clone(), |category| category.name_vi);
    let province_name = seed_data::provinces()
        .into_iter()
        .find(|province| province.code == province_slug)
        .map_or_else(|| province_slug.clone(), |province| province.name_vi);
    Ok(ok(
        &request_id.0,
        json!({
            "category": {
                "slug": category_slug, "code": category_slug,
                "name": category_name, "nameVi": category_name,
            },
            "province": {
                "slug": province_slug, "code": province_slug,
                "name": province_name, "nameVi": province_name,
            },
            "vendors": vendors,
            "guides": guides,
        }),
    ))
}

// ---------------------------------------------------------------------------
// Recommendations (#49): explainable, featured never boosts silently
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecommendationQuery {
    budget_max: Option<i64>,
    province: Option<String>,
    style: Option<String>,
    date: Option<String>,
    category: Option<String>,
}

async fn recommendations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<RecommendationQuery>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let mut scored: Vec<(i64, Value)> = Vec::new();
    for profile in public_vendors(&state).await? {
        let payload = &profile.payload;
        // Hard constraints: category, budget ceiling, availability date.
        if let Some(category) = &query.category {
            if !norm_contains(&str_arr(payload, "categories"), category) {
                continue;
            }
        }
        let price = vendor_price_from(&profile, &prices);
        if let Some(budget_max) = query.budget_max {
            if price > 0 && price > budget_max {
                continue;
            }
        }
        if let Some(date) = &query.date {
            if b(payload, "availabilityEnabled")
                && str_arr(payload, "unavailableDates")
                    .iter()
                    .any(|unavailable| unavailable == date)
            {
                continue;
            }
        }
        let mut score: i64 = 0;
        let mut reasons: Vec<String> = Vec::new();
        if let Some(category) = &query.category {
            score += 3;
            reasons.push(format!("Đúng danh mục bạn đang tìm ({category})"));
        }
        if let Some(province) = &query.province {
            if norm_eq(s(payload, "province").unwrap_or_default(), province)
                || norm_contains(&str_arr(payload, "serviceAreas"), province)
            {
                score += 3;
                reasons.push(format!(
                    "Phục vụ tại {}",
                    s(payload, "province").unwrap_or_default()
                ));
            }
        }
        if let Some(style) = &query.style {
            if norm_contains(&str_arr(payload, "styles"), style) {
                score += 2;
                reasons.push(format!("Đúng phong cách {style}"));
            }
        }
        if let Some(budget_max) = query.budget_max {
            if price > 0 && price <= budget_max {
                score += 2;
                reasons.push("Giá từ nằm trong ngân sách của bạn".to_owned());
            }
        }
        if let Some(date) = &query.date {
            if b(payload, "availabilityEnabled") {
                score += 2;
                reasons.push(format!("Lịch khả dụng còn trống ngày {date}"));
            }
        }
        let (sum, count) = profile
            .scope_id
            .and_then(|org_id| ratings.get(&org_id).copied())
            .unwrap_or((0, 0));
        if count > 0 && rating_average(sum, count) >= 4.5 {
            score += 1;
            reasons.push(format!(
                "Đánh giá cao từ khách đã đặt ({:.1}/5, {count} đánh giá)",
                rating_average(sum, count)
            ));
        }
        reasons.push("Đã xác minh hồ sơ trên Wedding Hub".to_owned());
        if b(payload, "featured") {
            // Featured is disclosed, never a hidden ranking boost.
            reasons.push("Đối tác nổi bật (nhãn hiển thị, không ảnh hưởng thứ hạng)".to_owned());
        }
        let card = vendor_card(&profile, &ratings, &prices);
        scored.push((score, json!({ "vendor": card, "reasons": reasons })));
    }
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| {
                let rating = |item: &Value| {
                    item["vendor"]
                        .get("ratingAverage")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                };
                rating(&b.1).total_cmp(&rating(&a.1))
            })
            .then_with(|| s(&a.1["vendor"], "name").cmp(&s(&b.1["vendor"], "name")))
    });
    let items: Vec<Value> = scored
        .into_iter()
        .take(RECOMMENDATION_LIMIT)
        .map(|(_, item)| item)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

// ---------------------------------------------------------------------------
// Guides (#52) and freelancers (#48), public reads
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GuideQuery {
    category: Option<String>,
    region: Option<String>,
    q: Option<String>,
}

async fn list_guides(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<GuideQuery>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let items: Vec<Value> = all(&state, GUIDES)
        .await?
        .iter()
        .filter(|guide| is_public_guide(guide))
        .filter(|guide| {
            query.category.as_ref().is_none_or(|category| {
                norm_eq(s(&guide.payload, "category").unwrap_or_default(), category)
            }) && query.region.as_ref().is_none_or(|region| {
                norm_eq(s(&guide.payload, "region").unwrap_or_default(), region)
            }) && query.q.as_ref().is_none_or(|q| {
                let needle = norm(q);
                needle.is_empty()
                    || norm(&format!(
                        "{} {} {}",
                        s(&guide.payload, "title").unwrap_or_default(),
                        s(&guide.payload, "excerpt").unwrap_or_default(),
                        str_arr(&guide.payload, "tags").join(" "),
                    ))
                    .contains(&needle)
            })
        })
        .map(|guide| guide_view(guide, true))
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn guide_detail(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(slug): Path<String>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let guide = all(&state, GUIDES)
        .await?
        .into_iter()
        .find(|guide| is_public_guide(guide) && s(&guide.payload, "slug") == Some(slug.as_str()))
        .ok_or_else(ApiError::not_found)?;
    Ok(ok(&request_id.0, guide_view(&guide, true)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FreelancerQuery {
    role: Option<String>,
    province: Option<String>,
    q: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

async fn list_freelancers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<FreelancerQuery>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let items: Vec<Value> =
        all(&state, FREELANCER_PROFILES)
            .await?
            .iter()
            .filter(|profile| is_public_freelancer(profile))
            .filter(|profile| {
                query.role.as_ref().is_none_or(|role| {
                    norm_eq(s(&profile.payload, "role").unwrap_or_default(), role)
                }) && query.province.as_ref().is_none_or(|province| {
                    norm_eq(
                        s(&profile.payload, "province").unwrap_or_default(),
                        province,
                    )
                }) && query.q.as_ref().is_none_or(|q| {
                    let needle = norm(q);
                    needle.is_empty()
                        || norm(&format!(
                            "{} {} {}",
                            s(&profile.payload, "name").unwrap_or_default(),
                            s(&profile.payload, "intro").unwrap_or_default(),
                            str_arr(&profile.payload, "styles").join(" "),
                        ))
                        .contains(&needle)
                })
            })
            .map(freelancer_view)
            .collect();
    Ok(ok(&request_id.0, paged(items, query.page, query.page_size)))
}

async fn freelancer_detail(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(slug): Path<String>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let profile = all(&state, FREELANCER_PROFILES)
        .await?
        .into_iter()
        .find(|profile| {
            is_public_freelancer(profile) && s(&profile.payload, "slug") == Some(slug.as_str())
        })
        .ok_or_else(ApiError::not_found)?;
    Ok(ok(&request_id.0, freelancer_view(&profile)))
}

// ---------------------------------------------------------------------------
// Vendor profile + verification workflow (#35, #43)
// ---------------------------------------------------------------------------

const VENDOR_PROFILE_FIELDS: &[&str] = &[
    "name",
    "intro",
    "description",
    "address",
    "province",
    "district",
    "serviceAreas",
    "categories",
    "styles",
    "openingHours",
    "cancellationSummary",
    "portfolio",
    "coverUrl",
    "availabilityEnabled",
    "unavailableDates",
    "priceFromVnd",
];

fn default_vendor_payload(org: &Organization) -> Value {
    json!({
        "organizationId": org.id,
        "slug": org.slug,
        "name": org.name,
        "intro": "",
        "description": "",
        "address": "",
        "province": "",
        "district": "",
        "serviceAreas": [],
        "categories": [],
        "styles": [],
        "openingHours": "",
        "cancellationSummary": "",
        "portfolio": [],
        "coverUrl": null,
        "availabilityEnabled": false,
        "unavailableDates": [],
        "priceFromVnd": 0,
        "status": "draft",
        "published": false,
        "featured": false,
        "hidden": false,
        "isDemo": false,
        "verificationNote": null,
    })
}

async fn get_vendor_profile(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let org = state
        .store
        .organization_by_id(organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    if let Some(profile) = vendor_profile_of_org(&state, organization_id).await? {
        Ok(ok(
            &request_id.0,
            vendor_profile_view(&profile, &ratings, &prices),
        ))
    } else {
        // Synthesized draft so the editor form can load before the
        // first save; id stays null until the profile is persisted.
        let draft = MarketplaceEntity {
            kind: VENDOR_PROFILES.to_owned(),
            id: Uuid::nil(),
            scope_id: Some(organization_id),
            payload: default_vendor_payload(&org),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let mut view = vendor_profile_view(&draft, &ratings, &prices);
        set(&mut view, "id", Value::Null);
        Ok(ok(&request_id.0, view))
    }
}

async fn put_vendor_profile(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut org = state
        .store
        .organization_by_id(organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let existing = vendor_profile_of_org(&state, organization_id).await?;
    let mut payload = existing.as_ref().map_or_else(
        || default_vendor_payload(&org),
        |profile| profile.payload.clone(),
    );
    merge_patch(&mut payload, &body, VENDOR_PROFILE_FIELDS);
    // Optional slug change must stay unique across vendor profiles.
    if let Some(raw_slug) = s(&body, "slug") {
        let slug = slugify(raw_slug);
        let taken = all(&state, VENDOR_PROFILES).await?.iter().any(|profile| {
            profile.scope_id != Some(organization_id)
                && s(&profile.payload, "slug") == Some(slug.as_str())
        });
        if taken {
            return Err(ApiError::conflict(
                "SLUG_TAKEN",
                "Đường dẫn (slug) này đã được sử dụng.",
            ));
        }
        set(&mut payload, "slug", json!(slug));
    }
    // Submitting for verification moves draft/rejected profiles into the
    // admin queue; verified/suspended state is never changed by an edit.
    if b(&body, "submitForVerification") {
        let status = s(&payload, "status").unwrap_or("draft");
        if status == "draft" || status == "rejected" {
            set(&mut payload, "status", json!("pending"));
        }
    }
    set(&mut payload, "organizationId", json!(organization_id));
    let profile = match existing {
        Some(mut profile) => {
            profile.payload = payload;
            save_entity(&state, &profile).await?
        }
        None => create_entity(&state, VENDOR_PROFILES, Some(organization_id), payload).await?,
    };
    // Keep the organization name in sync with the storefront name.
    if let Some(name) = s(&profile.payload, "name") {
        if !name.trim().is_empty() && org.name != name {
            org.name = name.to_owned();
            state.store.update_organization(&org).await?;
        }
    }
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_profile.update",
        "vendor_profile",
        profile.id,
        json!({ "status": s(&profile.payload, "status") }),
    )
    .await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    Ok(ok(
        &request_id.0,
        vendor_profile_view(&profile, &ratings, &prices),
    ))
}

async fn publish_vendor_profile(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut profile = vendor_profile_of_org(&state, organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if s(&profile.payload, "status") != Some("verified") {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "VENDOR_NOT_VERIFIED",
            "Hồ sơ chưa được xác minh nên chưa thể hiện công khai. Hãy gửi xác minh và chờ quản trị duyệt.",
        ));
    }
    set(&mut profile.payload, "published", json!(true));
    set(&mut profile.payload, "hidden", json!(false));
    let profile = save_entity(&state, &profile).await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_profile.publish",
        "vendor_profile",
        profile.id,
        json!({}),
    )
    .await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    Ok(ok(
        &request_id.0,
        vendor_profile_view(&profile, &ratings, &prices),
    ))
}

async fn admin_vendor_verifications(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    ensure_demo_seed(&state).await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let mut profiles = all(&state, VENDOR_PROFILES).await?;
    // Pending queue first, then the rest by creation time.
    profiles.sort_by_key(|profile| {
        (
            s(&profile.payload, "status") != Some("pending"),
            profile.created_at,
        )
    });
    let mut items = Vec::new();
    for profile in &profiles {
        let mut view = vendor_profile_view(profile, &ratings, &prices);
        let organization = match profile.scope_id {
            Some(org_id) => state.store.organization_by_id(org_id).await?,
            None => None,
        };
        set(
            &mut view,
            "organization",
            organization.map_or(Value::Null, |org| {
                json!({
                    "id": org.id,
                    "name": org.name,
                    "slug": org.slug,
                    "kind": org.kind,
                    "status": org.status,
                })
            }),
        );
        items.push(view);
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn admin_set_verification(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(
        &body,
        "status",
        &["pending", "verified", "rejected", "suspended"],
        "",
    )?;
    let status = s(&body, "status").unwrap_or_default().to_owned();
    let mut profile = vendor_profile_of_org(&state, organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    set(&mut profile.payload, "status", json!(status));
    if let Some(note) = body.get("note") {
        set(&mut profile.payload, "verificationNote", note.clone());
    }
    if status != "verified" {
        // Losing verification immediately removes the public storefront.
        set(&mut profile.payload, "published", json!(false));
    }
    let profile = save_entity(&state, &profile).await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_profile.verification",
        "vendor_profile",
        profile.id,
        json!({ "status": status }),
    )
    .await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    Ok(ok(
        &request_id.0,
        vendor_profile_view(&profile, &ratings, &prices),
    ))
}

async fn admin_set_featured(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut profile = vendor_profile_of_org(&state, organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    set(
        &mut profile.payload,
        "featured",
        json!(b(&body, "featured")),
    );
    let profile = save_entity(&state, &profile).await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_profile.featured",
        "vendor_profile",
        profile.id,
        json!({ "featured": b(&body, "featured") }),
    )
    .await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    Ok(ok(
        &request_id.0,
        vendor_profile_view(&profile, &ratings, &prices),
    ))
}

// ---------------------------------------------------------------------------
// Service packages CRUD (#36)
// ---------------------------------------------------------------------------

const PACKAGE_FIELDS: &[&str] = &[
    "name",
    "category",
    "priceFromVnd",
    "priceToVnd",
    "unit",
    "includes",
    "excludes",
    "surcharges",
    "active",
];

fn validate_package(payload: &Value) -> ApiResult<()> {
    require_fields(payload, &["name"])?;
    if i(payload, "priceFromVnd") < 0 {
        return Err(ApiError::validation(
            "priceFromVnd",
            "INVALID_VALUE",
            "Giá không được âm.",
        ));
    }
    if let Some(price_to) = payload.get("priceToVnd").and_then(Value::as_i64) {
        if price_to < i(payload, "priceFromVnd") {
            return Err(ApiError::validation(
                "priceToVnd",
                "INVALID_VALUE",
                "Giá đến phải lớn hơn hoặc bằng giá từ.",
            ));
        }
    }
    Ok(())
}

async fn list_org_packages(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let items: Vec<Value> = all(&state, SERVICE_PACKAGES)
        .await?
        .iter()
        .filter(|package| package.scope_id == Some(organization_id))
        .map(package_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn create_org_package(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut payload = json!({});
    merge_patch(&mut payload, &body, PACKAGE_FIELDS);
    payload = with_defaults(
        payload,
        &json!({
            "category": "", "priceFromVnd": 0, "priceToVnd": null, "unit": "gói",
            "includes": [], "excludes": [], "surcharges": [], "active": true,
        }),
    );
    validate_package(&payload)?;
    set(&mut payload, "organizationId", json!(organization_id));
    let package = create_entity(&state, SERVICE_PACKAGES, Some(organization_id), payload).await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "service_package.create",
        "service_package",
        package.id,
        json!({}),
    )
    .await;
    Ok(created(&request_id.0, package_view(&package)))
}

async fn patch_org_package(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, package_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut package = get_scoped(&state, SERVICE_PACKAGES, organization_id, package_id).await?;
    merge_patch(&mut package.payload, &body, PACKAGE_FIELDS);
    validate_package(&package.payload)?;
    let package = save_entity(&state, &package).await?;
    Ok(ok(&request_id.0, package_view(&package)))
}

async fn delete_org_package(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, package_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    // DELETE deactivates (ngừng bán); the row stays for history.
    let mut package = get_scoped(&state, SERVICE_PACKAGES, organization_id, package_id).await?;
    set(&mut package.payload, "active", json!(false));
    let package = save_entity(&state, &package).await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "service_package.deactivate",
        "service_package",
        package.id,
        json!({}),
    )
    .await;
    Ok(ok(&request_id.0, package_view(&package)))
}

// ---------------------------------------------------------------------------
// Freelancer self-service + admin review (#48)
// ---------------------------------------------------------------------------

const FREELANCER_FIELDS: &[&str] = &[
    "name",
    "role",
    "intro",
    "description",
    "province",
    "styles",
    "priceFromVnd",
    "experienceYears",
    "portfolio",
    "coverUrl",
    "availabilityEnabled",
    "unavailableDates",
];

async fn own_freelancer(state: &AppState, user_id: Uuid) -> ApiResult<Option<MarketplaceEntity>> {
    Ok(all(state, FREELANCER_PROFILES)
        .await?
        .into_iter()
        .find(|profile| profile.scope_id == Some(user_id)))
}

async fn get_own_freelancer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    match own_freelancer(&state, principal.user_id).await? {
        Some(profile) => Ok(ok(&request_id.0, freelancer_view(&profile))),
        None => Err(ApiError::not_found()),
    }
}

async fn put_own_freelancer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let existing = own_freelancer(&state, principal.user_id).await?;
    let mut payload = existing.as_ref().map_or_else(
        || {
            json!({
                "userId": principal.user_id, "slug": "", "name": "", "role": "",
                "intro": "", "description": "", "province": "", "styles": [],
                "priceFromVnd": 0, "experienceYears": 0, "portfolio": [],
                "coverUrl": null, "availabilityEnabled": false,
                "unavailableDates": [], "status": "draft", "published": false,
                "featured": false, "hidden": false, "isDemo": false,
            })
        },
        |profile| profile.payload.clone(),
    );
    merge_patch(&mut payload, &body, FREELANCER_FIELDS);
    require_fields(&payload, &["name", "role"])?;
    // Self-service status is draft/pending only; verified state is kept
    // when editing an already verified profile without a status change.
    if let Some(status) = s(&body, "status") {
        if status == "draft" || status == "pending" {
            set(&mut payload, "status", json!(status));
            if status != "verified" {
                set(&mut payload, "published", json!(false));
            }
        } else {
            return Err(ApiError::validation(
                "status",
                "INVALID_VALUE",
                "Trạng thái hồ sơ tự do chỉ có thể là draft hoặc pending; xác minh do quản trị duyệt.",
            ));
        }
    }
    if let Some(raw_slug) = s(&body, "slug") {
        set(&mut payload, "slug", json!(slugify(raw_slug)));
    }
    if s(&payload, "slug").unwrap_or_default().is_empty() {
        let base = slugify(s(&payload, "name").unwrap_or("freelancer"));
        set(
            &mut payload,
            "slug",
            json!(format!(
                "{base}-{}",
                &principal.user_id.simple().to_string()[..8]
            )),
        );
    }
    let slug = s(&payload, "slug").unwrap_or_default().to_owned();
    let taken = all(&state, FREELANCER_PROFILES)
        .await?
        .iter()
        .any(|profile| {
            profile.scope_id != Some(principal.user_id)
                && s(&profile.payload, "slug") == Some(slug.as_str())
        });
    if taken {
        return Err(ApiError::conflict(
            "SLUG_TAKEN",
            "Đường dẫn (slug) này đã được sử dụng.",
        ));
    }
    set(&mut payload, "userId", json!(principal.user_id));
    let profile = match existing {
        Some(mut profile) => {
            profile.payload = payload;
            save_entity(&state, &profile).await?
        }
        None => {
            create_entity(
                &state,
                FREELANCER_PROFILES,
                Some(principal.user_id),
                payload,
            )
            .await?
        }
    };
    Ok(ok(&request_id.0, freelancer_view(&profile)))
}

async fn publish_own_freelancer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mut profile = own_freelancer(&state, principal.user_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    // Publishing sends the profile to admin review (pending); it becomes
    // public only after an admin verifies it.
    set(&mut profile.payload, "status", json!("pending"));
    set(&mut profile.payload, "published", json!(false));
    let profile = save_entity(&state, &profile).await?;
    Ok(ok(&request_id.0, freelancer_view(&profile)))
}

async fn admin_patch_freelancer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(freelancer_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut profile = get_entity(&state, FREELANCER_PROFILES, freelancer_id).await?;
    if let Some(status) = s(&body, "status") {
        if !["verified", "rejected", "suspended"].contains(&status) {
            return Err(ApiError::validation(
                "status",
                "INVALID_VALUE",
                "Trạng thái duyệt chỉ có thể là verified, rejected hoặc suspended.",
            ));
        }
        set(&mut profile.payload, "status", json!(status));
        set(
            &mut profile.payload,
            "published",
            json!(status == "verified"),
        );
        if status == "verified" {
            set(&mut profile.payload, "hidden", json!(false));
        }
    }
    if body.get("featured").is_some() {
        set(
            &mut profile.payload,
            "featured",
            json!(b(&body, "featured")),
        );
    }
    let profile = save_entity(&state, &profile).await?;
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "freelancer_profile.review",
        "freelancer_profile",
        profile.id,
        json!({ "status": s(&profile.payload, "status") }),
    )
    .await;
    Ok(ok(&request_id.0, freelancer_view(&profile)))
}

// ---------------------------------------------------------------------------
// RFQ -> leads -> quotes (#39, #40)
// ---------------------------------------------------------------------------

async fn create_quote_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    require_fields(&body, &["weddingProjectId", "category", "eventDate"])?;
    let project_id = uuid_of(&body, "weddingProjectId").ok_or_else(|| {
        ApiError::validation(
            "weddingProjectId",
            "INVALID_VALUE",
            "Hồ sơ cưới không hợp lệ.",
        )
    })?;
    require_project_editor(&state, project_id, principal.user_id).await?;
    let event_date = s(&body, "eventDate").unwrap_or_default().to_owned();
    if parse_date(Some(&event_date)).is_none() {
        return Err(ApiError::validation(
            "eventDate",
            "INVALID_VALUE",
            "Ngày sự kiện không hợp lệ (định dạng YYYY-MM-DD).",
        ));
    }
    let category = s(&body, "category").unwrap_or_default().to_owned();
    let vendor_ids: Vec<Uuid> = arr(&body, "vendorOrganizationIds")
        .iter()
        .filter_map(|value| value.as_str().and_then(|raw| Uuid::parse_str(raw).ok()))
        .collect();
    if vendor_ids.is_empty() {
        return Err(ApiError::validation(
            "vendorOrganizationIds",
            "REQUIRED",
            "Hãy chọn ít nhất một nhà cung cấp để gửi yêu cầu báo giá.",
        ));
    }
    if vendor_ids.len() > RFQ_MAX_VENDORS {
        return Err(ApiError::validation(
            "vendorOrganizationIds",
            "TOO_MANY",
            "Mỗi yêu cầu báo giá gửi tối đa 10 nhà cung cấp.",
        ));
    }
    let budget_min = i(&body, "budgetMinVnd");
    let budget_max = i(&body, "budgetMaxVnd");
    if budget_min < 0 || budget_max < 0 || (budget_max > 0 && budget_min > budget_max) {
        return Err(ApiError::validation(
            "budgetMaxVnd",
            "INVALID_VALUE",
            "Khoảng ngân sách không hợp lệ.",
        ));
    }
    // Only public (published + verified) vendors can receive RFQs.
    let profiles = all(&state, VENDOR_PROFILES).await?;
    for vendor_id in &vendor_ids {
        let public = profiles
            .iter()
            .any(|profile| profile.scope_id == Some(*vendor_id) && is_public_vendor(profile));
        if !public {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "VENDOR_NOT_AVAILABLE",
                "Một nhà cung cấp được chọn chưa công khai hoặc chưa được xác minh.",
            ));
        }
    }
    let now = Utc::now();
    let my_requests: Vec<MarketplaceEntity> = all(&state, QUOTE_REQUESTS)
        .await?
        .into_iter()
        .filter(|request| uuid_of(&request.payload, "coupleUserId") == Some(principal.user_id))
        .collect();
    // Anti-spam: at most RFQ_MAX_PER_HOUR requests per user per hour.
    let recent = my_requests
        .iter()
        .filter(|request| request.created_at > now - Duration::hours(1))
        .count();
    if recent >= RFQ_MAX_PER_HOUR {
        return Err(ApiError::rate_limited());
    }
    // Duplicate detection: same user + vendor + event date + category
    // within the duplicate window is a 409, not a second lead.
    let my_leads = all(&state, VENDOR_LEADS).await?;
    for request in &my_requests {
        if s(&request.payload, "status") == Some("cancelled")
            || request.created_at <= now - Duration::days(RFQ_DUPLICATE_WINDOW_DAYS)
            || s(&request.payload, "eventDate") != Some(event_date.as_str())
            || !norm_eq(
                s(&request.payload, "category").unwrap_or_default(),
                &category,
            )
        {
            continue;
        }
        let duplicate = my_leads.iter().any(|lead| {
            uuid_of(&lead.payload, "requestId") == Some(request.id)
                && lead
                    .scope_id
                    .is_some_and(|org_id| vendor_ids.contains(&org_id))
        });
        if duplicate {
            return Err(ApiError::conflict(
                "DUPLICATE_QUOTE_REQUEST",
                "Bạn đã gửi yêu cầu báo giá tương tự tới nhà cung cấp này cho cùng ngày và danh mục trong 7 ngày qua.",
            ));
        }
    }
    let user = state
        .store
        .user_by_id(principal.user_id)
        .await?
        .ok_or_else(ApiError::unauthenticated)?;
    let share_phone = b(&body, "sharePhone");
    let request = create_entity(
        &state,
        QUOTE_REQUESTS,
        Some(project_id),
        json!({
            "weddingProjectId": project_id,
            "coupleUserId": principal.user_id,
            "coupleName": user.display_name,
            // Stored only with explicit consent to share with vendors.
            "couplePhone": if share_phone { json!(user.phone) } else { Value::Null },
            "category": category,
            "eventDate": event_date,
            "province": s(&body, "province").unwrap_or_default(),
            "venue": s(&body, "venue").unwrap_or_default(),
            "guestCount": i(&body, "guestCount"),
            "budgetMinVnd": budget_min,
            "budgetMaxVnd": budget_max,
            "needs": s(&body, "needs").unwrap_or_default(),
            "sharePhone": share_phone,
            "status": "open",
        }),
    )
    .await?;
    let mut leads = Vec::new();
    for vendor_id in &vendor_ids {
        let lead = create_entity(
            &state,
            VENDOR_LEADS,
            Some(*vendor_id),
            json!({
                "requestId": request.id,
                "organizationId": vendor_id,
                "status": "new",
                "respondedAt": null,
            }),
        )
        .await?;
        let vendor_name = profiles
            .iter()
            .find(|profile| profile.scope_id == Some(*vendor_id))
            .map_or_else(String::new, |profile| {
                s(&profile.payload, "name").unwrap_or_default().to_owned()
            });
        // One message thread per lead, created up front (#41).
        create_entity(
            &state,
            MESSAGE_THREADS,
            Some(request.id),
            json!({
                "leadId": lead.id,
                "requestId": request.id,
                "organizationId": vendor_id,
                "vendorName": vendor_name,
                "coupleUserId": principal.user_id,
                "coupleName": user.display_name,
                "lastMessageAt": null,
            }),
        )
        .await?;
        notify_org_managers(
            &state,
            *vendor_id,
            "quote_request_received",
            &[("category", &category), ("eventDate", &event_date)],
        )
        .await;
        leads.push(lead_view(&state, &lead).await?);
    }
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "quote_request.create",
        "quote_request",
        request.id,
        json!({ "vendors": vendor_ids.len(), "category": category }),
    )
    .await;
    let mut view = request_view(&request, true);
    set(&mut view, "leads", json!(leads));
    Ok(created(&request_id.0, view))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuoteRequestQuery {
    wedding_project_id: Option<Uuid>,
}

async fn own_quote_request(
    state: &AppState,
    request_id: Uuid,
    user_id: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let request = get_entity(state, QUOTE_REQUESTS, request_id).await?;
    if uuid_of(&request.payload, "coupleUserId") == Some(user_id) {
        Ok(request)
    } else {
        // Another couple's RFQ is indistinguishable from a missing one.
        Err(ApiError::not_found())
    }
}

async fn leads_of_request(state: &AppState, request_id: Uuid) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(all(state, VENDOR_LEADS)
        .await?
        .into_iter()
        .filter(|lead| uuid_of(&lead.payload, "requestId") == Some(request_id))
        .collect())
}

async fn quotes_of_request(
    state: &AppState,
    request_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    let mut quotes: Vec<_> = all(state, VENDOR_QUOTES)
        .await?
        .into_iter()
        .filter(|quote| uuid_of(&quote.payload, "requestId") == Some(request_id))
        .collect();
    quotes.sort_by_key(|quote| quote.created_at);
    Ok(quotes)
}

async fn list_quote_requests(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<QuoteRequestQuery>,
) -> ApiResult<Response> {
    let mut requests: Vec<_> = all(&state, QUOTE_REQUESTS)
        .await?
        .into_iter()
        .filter(|request| uuid_of(&request.payload, "coupleUserId") == Some(principal.user_id))
        .filter(|request| {
            query
                .wedding_project_id
                .is_none_or(|project_id| request.scope_id == Some(project_id))
        })
        .collect();
    requests.sort_by_key(|request| std::cmp::Reverse(request.created_at));
    let mut items = Vec::new();
    for request in &requests {
        let mut view = request_view(request, true);
        let leads = leads_of_request(&state, request.id).await?;
        let mut lead_views = Vec::new();
        for lead in &leads {
            lead_views.push(lead_view(&state, lead).await?);
        }
        set(&mut view, "leads", json!(lead_views));
        items.push(view);
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn get_quote_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_request_id): Path<Uuid>,
) -> ApiResult<Response> {
    let request = own_quote_request(&state, quote_request_id, principal.user_id).await?;
    let mut lead_views = Vec::new();
    for lead in leads_of_request(&state, request.id).await? {
        lead_views.push(lead_view(&state, &lead).await?);
    }
    let quotes: Vec<Value> = quotes_of_request(&state, request.id)
        .await?
        .iter()
        .map(quote_view)
        .collect();
    Ok(ok(
        &request_id.0,
        json!({
            "request": request_view(&request, true),
            "leads": lead_views,
            "quotes": quotes,
        }),
    ))
}

async fn cancel_quote_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_request_id): Path<Uuid>,
) -> ApiResult<Response> {
    let mut request = own_quote_request(&state, quote_request_id, principal.user_id).await?;
    set(&mut request.payload, "status", json!("cancelled"));
    let request = save_entity(&state, &request).await?;
    for mut lead in leads_of_request(&state, request.id).await? {
        if s(&lead.payload, "status") != Some("closed") {
            set(&mut lead.payload, "status", json!("closed"));
            save_entity(&state, &lead).await?;
        }
    }
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "quote_request.cancel",
        "quote_request",
        request.id,
        json!({}),
    )
    .await;
    Ok(ok(&request_id.0, request_view(&request, true)))
}

async fn quote_comparison(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_request_id): Path<Uuid>,
) -> ApiResult<Response> {
    let request = own_quote_request(&state, quote_request_id, principal.user_id).await?;
    // Comparison shows the current (non-superseded) quote per vendor,
    // cheapest total first, same structure for every vendor (#40).
    let mut quotes: Vec<Value> = quotes_of_request(&state, request.id)
        .await?
        .iter()
        .filter(|quote| s(&quote.payload, "status") == Some("active"))
        .map(quote_view)
        .collect();
    quotes.sort_by_key(|quote| i(quote, "totalVnd"));
    Ok(ok(&request_id.0, json!({ "quotes": quotes })))
}

async fn list_leads(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let mut leads: Vec<_> = all(&state, VENDOR_LEADS)
        .await?
        .into_iter()
        .filter(|lead| lead.scope_id == Some(organization_id))
        .collect();
    leads.sort_by_key(|lead| std::cmp::Reverse(lead.created_at));
    let mut items = Vec::new();
    for lead in &leads {
        items.push(lead_view(&state, lead).await?);
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn get_lead(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, lead_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let lead = get_scoped(&state, VENDOR_LEADS, organization_id, lead_id).await?;
    Ok(ok(&request_id.0, lead_view(&state, &lead).await?))
}

async fn patch_lead(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, lead_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_enum(
        &body,
        "status",
        &["seen", "responded", "declined", "closed"],
        "",
    )?;
    let status = s(&body, "status").unwrap_or_default().to_owned();
    let mut lead = get_scoped(&state, VENDOR_LEADS, organization_id, lead_id).await?;
    set(&mut lead.payload, "status", json!(status));
    if status == "responded" && lead.payload.get("respondedAt").is_none_or(Value::is_null) {
        set(&mut lead.payload, "respondedAt", json!(Utc::now()));
    }
    let lead = save_entity(&state, &lead).await?;
    Ok(ok(&request_id.0, lead_view(&state, &lead).await?))
}

/// Round a float money computation back to integer VND. Goes through
/// text formatting so no silent `as` conversion can truncate.
fn money_from_float(value: f64) -> i64 {
    format!("{:.0}", value.round()).parse().unwrap_or(0)
}

fn money_to_float(value: i64) -> f64 {
    value.to_string().parse().unwrap_or(0.0)
}

async fn create_quote(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, lead_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut lead = get_scoped(&state, VENDOR_LEADS, organization_id, lead_id).await?;
    let request_id_value = uuid_of(&lead.payload, "requestId").ok_or_else(ApiError::not_found)?;
    let request = get_entity(&state, QUOTE_REQUESTS, request_id_value).await?;
    if s(&request.payload, "status") == Some("cancelled") {
        return Err(ApiError::conflict(
            "QUOTE_REQUEST_CANCELLED",
            "Yêu cầu báo giá đã bị hủy.",
        ));
    }
    let valid_until = s(&body, "validUntil").unwrap_or_default().to_owned();
    if parse_datetime(Some(&valid_until)).is_none() {
        return Err(ApiError::validation(
            "validUntil",
            "INVALID_VALUE",
            "Hạn báo giá không hợp lệ.",
        ));
    }
    let raw_items = arr(&body, "lineItems");
    if raw_items.is_empty() {
        return Err(ApiError::validation(
            "lineItems",
            "REQUIRED",
            "Báo giá cần ít nhất một hạng mục.",
        ));
    }
    let mut line_items = Vec::new();
    let mut subtotal: i64 = 0;
    for item in raw_items {
        let label = s(item, "label").unwrap_or_default().trim().to_owned();
        let quantity = item.get("quantity").and_then(Value::as_f64).unwrap_or(0.0);
        let unit_price = i(item, "unitPriceVnd");
        if label.is_empty() || quantity <= 0.0 || unit_price < 0 {
            return Err(ApiError::validation(
                "lineItems",
                "INVALID_VALUE",
                "Mỗi hạng mục cần tên, số lượng dương và đơn giá không âm.",
            ));
        }
        let amount = money_from_float(quantity * money_to_float(unit_price));
        subtotal += amount;
        line_items.push(json!({
            "label": label,
            "quantity": item.get("quantity").cloned().unwrap_or(json!(1)),
            "unitPriceVnd": unit_price,
            "amountVnd": amount,
        }));
    }
    // VAT semantics: vatIncluded=true means line prices already contain
    // VAT (total = subtotal, vatAmount is the included portion);
    // vatIncluded=false adds VAT on top so comparison totals stay honest.
    let vat_included = b(&body, "vatIncluded");
    let vat_rate = body
        .get("vatRatePercent")
        .and_then(Value::as_f64)
        .unwrap_or(DEFAULT_VAT_RATE_PERCENT);
    if !(0.0..=100.0).contains(&vat_rate) {
        return Err(ApiError::validation(
            "vatRatePercent",
            "INVALID_VALUE",
            "Thuế suất VAT phải từ 0 đến 100%.",
        ));
    }
    let vat_amount = if vat_included {
        money_from_float(money_to_float(subtotal) * vat_rate / (100.0 + vat_rate))
    } else {
        money_from_float(money_to_float(subtotal) * vat_rate / 100.0)
    };
    let total = if vat_included {
        subtotal
    } else {
        subtotal + vat_amount
    };
    // Versioned quotes: the new version supersedes earlier ones (#40).
    let existing: Vec<MarketplaceEntity> = all(&state, VENDOR_QUOTES)
        .await?
        .into_iter()
        .filter(|quote| uuid_of(&quote.payload, "leadId") == Some(lead_id))
        .collect();
    let version = existing
        .iter()
        .map(|quote| i(&quote.payload, "version"))
        .max()
        .unwrap_or(0)
        + 1;
    for mut old in existing {
        if s(&old.payload, "status") == Some("active") {
            set(&mut old.payload, "status", json!("superseded"));
            save_entity(&state, &old).await?;
        }
    }
    let vendor_name = vendor_profile_of_org(&state, organization_id)
        .await?
        .map_or_else(String::new, |profile| {
            s(&profile.payload, "name").unwrap_or_default().to_owned()
        });
    let quote = create_entity(
        &state,
        VENDOR_QUOTES,
        Some(organization_id),
        json!({
            "leadId": lead_id,
            "requestId": request_id_value,
            "organizationId": organization_id,
            "vendorName": vendor_name,
            "version": version,
            "status": "active",
            "validUntil": valid_until,
            "lineItems": line_items,
            "subtotalVnd": subtotal,
            "vatIncluded": vat_included,
            "vatRatePercent": vat_rate,
            "vatAmountVnd": vat_amount,
            "totalVnd": total,
            "terms": s(&body, "terms").unwrap_or_default(),
            "excludes": str_arr(&body, "excludes"),
        }),
    )
    .await?;
    set(&mut lead.payload, "status", json!("responded"));
    if lead.payload.get("respondedAt").is_none_or(Value::is_null) {
        set(&mut lead.payload, "respondedAt", json!(Utc::now()));
    }
    save_entity(&state, &lead).await?;
    if let Some(couple_user_id) = uuid_of(&request.payload, "coupleUserId") {
        let _ = notifications::notify(
            &state,
            couple_user_id,
            Some(organization_id),
            "quote_received",
            &[("vendorName", &vendor_name)],
        )
        .await;
    }
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_quote.create",
        "vendor_quote",
        quote.id,
        json!({ "version": version, "totalVnd": total }),
    )
    .await;
    Ok(created(&request_id.0, quote_view(&quote)))
}

// ---------------------------------------------------------------------------
// Messaging (#41)
// ---------------------------------------------------------------------------

fn thread_accessible(principal: &Principal, thread: &MarketplaceEntity) -> bool {
    uuid_of(&thread.payload, "coupleUserId") == Some(principal.user_id)
        || thread.scope_id.is_some_and(|_| {
            uuid_of(&thread.payload, "organizationId")
                .is_some_and(|org_id| principal.role_in_org(org_id).is_some())
        })
}

fn thread_view(thread: &MarketplaceEntity) -> Value {
    json!({
        "id": thread.id,
        "leadId": thread.payload.get("leadId").cloned().unwrap_or(Value::Null),
        "requestId": thread.payload.get("requestId").cloned().unwrap_or(Value::Null),
        "organizationId": thread.payload.get("organizationId").cloned().unwrap_or(Value::Null),
        "vendorName": s(&thread.payload, "vendorName").unwrap_or_default(),
        "coupleName": s(&thread.payload, "coupleName").unwrap_or_default(),
        "lastMessageAt": thread.payload.get("lastMessageAt").cloned().unwrap_or(Value::Null),
    })
}

async fn list_threads(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mut threads: Vec<_> = all(&state, MESSAGE_THREADS)
        .await?
        .into_iter()
        .filter(|thread| thread_accessible(&principal, thread))
        .collect();
    threads.sort_by_key(|thread| std::cmp::Reverse(thread.updated_at));
    let items: Vec<Value> = threads.iter().map(thread_view).collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn accessible_thread(
    state: &AppState,
    principal: &Principal,
    thread_id: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let thread = get_entity(state, MESSAGE_THREADS, thread_id).await?;
    if thread_accessible(principal, &thread) {
        Ok(thread)
    } else {
        Err(ApiError::not_found())
    }
}

async fn list_messages(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(thread_id): Path<Uuid>,
) -> ApiResult<Response> {
    let thread = accessible_thread(&state, &principal, thread_id).await?;
    let mut messages: Vec<_> = all(&state, MESSAGES)
        .await?
        .into_iter()
        .filter(|message| message.scope_id == Some(thread.id) && !b(&message.payload, "hidden"))
        .collect();
    messages.sort_by_key(|message| message.created_at);
    let items: Vec<Value> = messages
        .iter()
        .map(|message| {
            json!({
                "id": message.id,
                "threadId": thread.id,
                "senderUserId": message.payload.get("senderUserId").cloned().unwrap_or(Value::Null),
                "senderName": s(&message.payload, "senderName").unwrap_or_default(),
                "body": s(&message.payload, "body").unwrap_or_default(),
                "createdAt": message.created_at,
            })
        })
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn create_message(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(thread_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut thread = accessible_thread(&state, &principal, thread_id).await?;
    let text = s(&body, "body").unwrap_or_default().trim().to_owned();
    if text.is_empty() || text.chars().count() > MESSAGE_MAX_CHARS {
        return Err(ApiError::validation(
            "body",
            "INVALID_VALUE",
            "Tin nhắn không được trống và tối đa 4000 ký tự.",
        ));
    }
    let sender = state
        .store
        .user_by_id(principal.user_id)
        .await?
        .ok_or_else(ApiError::unauthenticated)?;
    let message = create_entity(
        &state,
        MESSAGES,
        Some(thread.id),
        json!({
            "threadId": thread.id,
            "senderUserId": principal.user_id,
            "senderName": sender.display_name,
            "body": text,
            "hidden": false,
        }),
    )
    .await?;
    set(
        &mut thread.payload,
        "lastMessageAt",
        json!(message.created_at),
    );
    save_entity(&state, &thread).await?;
    // Notify the other side of the thread.
    let couple_user_id = uuid_of(&thread.payload, "coupleUserId");
    if couple_user_id == Some(principal.user_id) {
        if let Some(org_id) = uuid_of(&thread.payload, "organizationId") {
            notify_org_managers(
                &state,
                org_id,
                "message_received",
                &[("senderName", &sender.display_name)],
            )
            .await;
        }
    } else if let Some(couple_user_id) = couple_user_id {
        let _ = notifications::notify(
            &state,
            couple_user_id,
            uuid_of(&thread.payload, "organizationId"),
            "message_received",
            &[("senderName", &sender.display_name)],
        )
        .await;
    }
    Ok(created(
        &request_id.0,
        json!({
            "id": message.id,
            "threadId": thread.id,
            "senderUserId": principal.user_id,
            "senderName": sender.display_name,
            "body": s(&message.payload, "body").unwrap_or_default(),
            "createdAt": message.created_at,
        }),
    ))
}

// ---------------------------------------------------------------------------
// Favorites + shortlist sharing (#47)
// ---------------------------------------------------------------------------

async fn favorites_of_project(
    state: &AppState,
    project_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(all(state, FAVORITES)
        .await?
        .into_iter()
        .filter(|favorite| favorite.scope_id == Some(project_id))
        .collect())
}

async fn favorite_view(
    state: &AppState,
    favorite: &MarketplaceEntity,
    ratings: &HashMap<Uuid, (i64, i64)>,
    prices: &HashMap<Uuid, i64>,
) -> ApiResult<Value> {
    let vendor_org_id = uuid_of(&favorite.payload, "vendorOrganizationId");
    let vendor = match vendor_org_id {
        Some(org_id) => vendor_profile_of_org(state, org_id)
            .await?
            .map(|profile| vendor_card(&profile, ratings, prices)),
        None => None,
    };
    Ok(json!({
        "id": favorite.id,
        "vendorOrganizationId": vendor_org_id,
        "note": s(&favorite.payload, "note").unwrap_or_default(),
        "vendor": vendor,
    }))
}

async fn list_favorites(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Response> {
    project_role(&state, project_id, principal.user_id).await?;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let mut items = Vec::new();
    for favorite in favorites_of_project(&state, project_id).await? {
        items.push(favorite_view(&state, &favorite, &ratings, &prices).await?);
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn create_favorite(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    require_project_editor(&state, project_id, principal.user_id).await?;
    let vendor_org_id = uuid_of(&body, "vendorOrganizationId").ok_or_else(|| {
        ApiError::validation(
            "vendorOrganizationId",
            "REQUIRED",
            "Hãy chọn nhà cung cấp để lưu vào danh sách yêu thích.",
        )
    })?;
    let profile = vendor_profile_of_org(&state, vendor_org_id)
        .await?
        .filter(is_public_vendor)
        .ok_or_else(ApiError::not_found)?;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    // Idempotent: saving the same vendor twice returns the existing row.
    if let Some(existing) = favorites_of_project(&state, project_id)
        .await?
        .into_iter()
        .find(|favorite| uuid_of(&favorite.payload, "vendorOrganizationId") == Some(vendor_org_id))
    {
        return Ok(ok(
            &request_id.0,
            favorite_view(&state, &existing, &ratings, &prices).await?,
        ));
    }
    let favorite = create_entity(
        &state,
        FAVORITES,
        Some(project_id),
        json!({
            "vendorOrganizationId": vendor_org_id,
            "note": s(&body, "note").unwrap_or_default(),
        }),
    )
    .await?;
    let _ = profile;
    Ok(created(
        &request_id.0,
        favorite_view(&state, &favorite, &ratings, &prices).await?,
    ))
}

async fn patch_favorite(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((project_id, favorite_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_project_editor(&state, project_id, principal.user_id).await?;
    let mut favorite = get_scoped(&state, FAVORITES, project_id, favorite_id).await?;
    if let Some(note) = body.get("note") {
        set(&mut favorite.payload, "note", note.clone());
    }
    let favorite = save_entity(&state, &favorite).await?;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    Ok(ok(
        &request_id.0,
        favorite_view(&state, &favorite, &ratings, &prices).await?,
    ))
}

async fn delete_favorite(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((project_id, favorite_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    require_project_editor(&state, project_id, principal.user_id).await?;
    let favorite = get_scoped(&state, FAVORITES, project_id, favorite_id).await?;
    state
        .store
        .delete_marketplace_entity(FAVORITES, favorite.id)
        .await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

async fn share_favorites(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_project_editor(&state, project_id, principal.user_id).await?;
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    create_entity(
        &state,
        SHORTLIST_SHARES,
        Some(project_id),
        json!({ "tokenHash": hash_token(&token), "createdBy": principal.user_id }),
    )
    .await?;
    Ok(created(
        &request_id.0,
        json!({
            "token": token,
            "path": format!("/api/v1/public/shortlists/{token}"),
        }),
    ))
}

async fn public_shortlist(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(token): Path<String>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let token_hash = hash_token(&token);
    let share = all(&state, SHORTLIST_SHARES)
        .await?
        .into_iter()
        .find(|share| s(&share.payload, "tokenHash") == Some(token_hash.as_str()))
        .ok_or_else(ApiError::not_found)?;
    let project_id = share.scope_id.ok_or_else(ApiError::not_found)?;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let mut items = Vec::new();
    for favorite in favorites_of_project(&state, project_id).await? {
        let Some(vendor_org_id) = uuid_of(&favorite.payload, "vendorOrganizationId") else {
            continue;
        };
        // Read-only public view: only vendors still public are shown.
        if let Some(profile) = vendor_profile_of_org(&state, vendor_org_id)
            .await?
            .filter(is_public_vendor)
        {
            let mut card = vendor_card(&profile, &ratings, &prices);
            set(
                &mut card,
                "note",
                json!(s(&favorite.payload, "note").unwrap_or_default()),
            );
            set(&mut card, "favoriteId", json!(favorite.id));
            items.push(card);
        }
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

// ---------------------------------------------------------------------------
// Coupons + empty-slot offers (#44, #45)
// ---------------------------------------------------------------------------

const COUPON_FIELDS: &[&str] = &[
    "code",
    "title",
    "kind",
    "discountType",
    "discountValue",
    "maxDiscountVnd",
    "minAmountVnd",
    "validFrom",
    "validUntil",
    "eventDateFrom",
    "eventDateTo",
    "weekdays",
    "categories",
    "provinces",
    "usageLimit",
    "perUserLimit",
    "costBearer",
    "active",
];

fn validate_coupon_payload(payload: &Value) -> ApiResult<()> {
    require_fields(payload, &["code", "title"])?;
    require_enum(payload, "kind", &["standard", "empty_slot"], "standard")?;
    require_enum(payload, "discountType", &["percent", "fixed"], "percent")?;
    require_enum(
        payload,
        "costBearer",
        &["vendor", "platform", "shared"],
        "vendor",
    )?;
    let value = i(payload, "discountValue");
    match s(payload, "discountType").unwrap_or("percent") {
        "percent" if !(1..=100).contains(&value) => {
            return Err(ApiError::validation(
                "discountValue",
                "INVALID_VALUE",
                "Giảm theo phần trăm phải từ 1 đến 100%.",
            ));
        }
        "fixed" if value <= 0 => {
            return Err(ApiError::validation(
                "discountValue",
                "INVALID_VALUE",
                "Số tiền giảm phải lớn hơn 0.",
            ));
        }
        _ => {}
    }
    for field in ["validFrom", "validUntil", "eventDateFrom", "eventDateTo"] {
        if let Some(raw) = s(payload, field) {
            if parse_date(Some(raw)).is_none() {
                return Err(ApiError::validation(
                    field,
                    "INVALID_VALUE",
                    "Ngày không hợp lệ (định dạng YYYY-MM-DD).",
                ));
            }
        }
    }
    Ok(())
}

async fn create_coupon_entity(
    state: &AppState,
    organization_id: Option<Uuid>,
    body: &Value,
) -> ApiResult<MarketplaceEntity> {
    let mut payload = json!({});
    merge_patch(&mut payload, body, COUPON_FIELDS);
    payload = with_defaults(
        payload,
        &json!({
            "kind": "standard", "discountType": "percent", "discountValue": 0,
            "maxDiscountVnd": null, "minAmountVnd": 0, "validFrom": null,
            "validUntil": null, "eventDateFrom": null, "eventDateTo": null,
            "weekdays": [], "categories": [], "provinces": [],
            "usageLimit": null, "perUserLimit": null,
            "costBearer": if organization_id.is_some() { "vendor" } else { "platform" },
            "active": true,
        }),
    );
    validate_coupon_payload(&payload)?;
    let code = s(&payload, "code")
        .unwrap_or_default()
        .trim()
        .to_uppercase();
    set(&mut payload, "code", json!(code));
    set(&mut payload, "organizationId", json!(organization_id));
    set(&mut payload, "usedCount", json!(0));
    set(&mut payload, "isDemo", json!(false));
    let duplicate = all(state, COUPONS).await?.iter().any(|coupon| {
        coupon.scope_id == organization_id
            && s(&coupon.payload, "code")
                .is_some_and(|existing| existing.eq_ignore_ascii_case(&code))
    });
    if duplicate {
        return Err(ApiError::conflict(
            "COUPON_CODE_TAKEN",
            "Mã giảm giá này đã tồn tại trong phạm vi của bạn.",
        ));
    }
    create_entity(state, COUPONS, organization_id, payload).await
}

async fn list_org_coupons(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let items: Vec<Value> = all(&state, COUPONS)
        .await?
        .iter()
        .filter(|coupon| coupon.scope_id == Some(organization_id))
        .map(coupon_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn create_org_coupon(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let coupon = create_coupon_entity(&state, Some(organization_id), &body).await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "coupon.create",
        "coupon",
        coupon.id,
        json!({ "code": s(&coupon.payload, "code") }),
    )
    .await;
    Ok(created(&request_id.0, coupon_view(&coupon)))
}

async fn patch_org_coupon(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, coupon_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut coupon = get_scoped(&state, COUPONS, organization_id, coupon_id).await?;
    merge_patch(&mut coupon.payload, &body, COUPON_FIELDS);
    validate_coupon_payload(&coupon.payload)?;
    if let Some(code) = s(&coupon.payload, "code") {
        let code = code.trim().to_uppercase();
        set(&mut coupon.payload, "code", json!(code));
    }
    let coupon = save_entity(&state, &coupon).await?;
    Ok(ok(&request_id.0, coupon_view(&coupon)))
}

async fn admin_create_coupon(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    // Platform coupons have no owning organization.
    let coupon = create_coupon_entity(&state, None, &body).await?;
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "coupon.create_platform",
        "coupon",
        coupon.id,
        json!({ "code": s(&coupon.payload, "code") }),
    )
    .await;
    Ok(created(&request_id.0, coupon_view(&coupon)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CouponValidateQuery {
    code: Option<String>,
    organization_id: Option<Uuid>,
    category: Option<String>,
    province: Option<String>,
    event_date: Option<String>,
    amount_vnd: Option<i64>,
}

struct CouponContext {
    organization_id: Option<Uuid>,
    category: Option<String>,
    province: Option<String>,
    event_date: Option<NaiveDate>,
    amount_vnd: i64,
}

/// Weekday match accepting JS numbering (Sun=0..Sat=6), ISO numbering
/// (Mon=1..Sun=7) and English short names, since clients send all three.
fn weekday_matches(weekdays: &[Value], date: NaiveDate) -> bool {
    if weekdays.is_empty() {
        return true;
    }
    let iso = i64::from(date.weekday().number_from_monday());
    let js = iso % 7;
    let names = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let name = names[usize::try_from(iso - 1).unwrap_or(0)];
    weekdays.iter().any(|value| match value {
        Value::Number(number) => number.as_i64().is_some_and(|day| day == iso || day == js),
        Value::String(text) => text.trim().to_lowercase().starts_with(name),
        _ => false,
    })
}

async fn find_coupon(
    state: &AppState,
    code: &str,
    organization_id: Option<Uuid>,
) -> ApiResult<Option<MarketplaceEntity>> {
    let coupons = all(state, COUPONS).await?;
    let matches_code = |coupon: &MarketplaceEntity| {
        s(&coupon.payload, "code").is_some_and(|existing| existing.eq_ignore_ascii_case(code))
    };
    // Prefer the vendor's own coupon, then a platform coupon, then (when
    // no organization was given) any coupon with that code.
    Ok(coupons
        .iter()
        .find(|coupon| matches_code(coupon) && coupon.scope_id == organization_id)
        .or_else(|| {
            coupons
                .iter()
                .find(|coupon| matches_code(coupon) && coupon.scope_id.is_none())
        })
        .or_else(|| {
            if organization_id.is_none() {
                coupons.iter().find(|coupon| matches_code(coupon))
            } else {
                None
            }
        })
        .cloned())
}

/// Returns (valid, discountVnd, reason, reasonCode).
async fn evaluate_coupon(
    state: &AppState,
    coupon: &MarketplaceEntity,
    user_id: Uuid,
    context: &CouponContext,
) -> ApiResult<(bool, i64, String, &'static str)> {
    let payload = &coupon.payload;
    let invalid = |reason: &str, code: &'static str| (false, 0, reason.to_owned(), code);
    if !b(payload, "active") {
        return Ok(invalid("Mã giảm giá đã bị tắt.", "COUPON_INACTIVE"));
    }
    if let (Some(coupon_org), Some(context_org)) = (coupon.scope_id, context.organization_id) {
        if coupon_org != context_org {
            return Ok(invalid(
                "Mã giảm giá không áp dụng cho nhà cung cấp này.",
                "COUPON_WRONG_VENDOR",
            ));
        }
    }
    let today = Utc::now().date_naive();
    if let Some(from) = parse_date(s(payload, "validFrom")) {
        if today < from {
            return Ok(invalid(
                "Mã giảm giá chưa đến ngày áp dụng.",
                "COUPON_NOT_STARTED",
            ));
        }
    }
    if let Some(until) = parse_date(s(payload, "validUntil")) {
        if today > until {
            return Ok(invalid("Mã giảm giá đã hết hạn.", "COUPON_EXPIRED"));
        }
    }
    if let Some(event_date) = context.event_date {
        if let Some(from) = parse_date(s(payload, "eventDateFrom")) {
            if event_date < from {
                return Ok(invalid(
                    "Ngày sự kiện nằm ngoài thời gian áp dụng của mã.",
                    "COUPON_EVENT_WINDOW",
                ));
            }
        }
        if let Some(to) = parse_date(s(payload, "eventDateTo")) {
            if event_date > to {
                return Ok(invalid(
                    "Ngày sự kiện nằm ngoài thời gian áp dụng của mã.",
                    "COUPON_EVENT_WINDOW",
                ));
            }
        }
        if !weekday_matches(arr(payload, "weekdays"), event_date) {
            return Ok(invalid(
                "Mã giảm giá không áp dụng cho thứ của ngày sự kiện.",
                "COUPON_WEEKDAY",
            ));
        }
    }
    let categories = str_arr(payload, "categories");
    if !categories.is_empty() {
        match &context.category {
            Some(category) if norm_contains(&categories, category) => {}
            _ => {
                return Ok(invalid(
                    "Mã giảm giá không áp dụng cho danh mục này.",
                    "COUPON_CATEGORY",
                ));
            }
        }
    }
    let provinces = str_arr(payload, "provinces");
    if !provinces.is_empty() {
        match &context.province {
            Some(province) if norm_contains(&provinces, province) => {}
            _ => {
                return Ok(invalid(
                    "Mã giảm giá không áp dụng cho khu vực này.",
                    "COUPON_PROVINCE",
                ));
            }
        }
    }
    if context.amount_vnd < i(payload, "minAmountVnd") {
        return Ok(invalid(
            "Giá trị đơn chưa đạt mức tối thiểu để dùng mã.",
            "COUPON_MIN_AMOUNT",
        ));
    }
    if let Some(limit) = payload.get("usageLimit").and_then(Value::as_i64) {
        if limit > 0 && i(payload, "usedCount") >= limit {
            return Ok(invalid(
                "Mã giảm giá đã hết lượt sử dụng.",
                "COUPON_USAGE_LIMIT",
            ));
        }
    }
    if let Some(limit) = payload.get("perUserLimit").and_then(Value::as_i64) {
        if limit > 0 {
            let used_by_user = all(state, COUPON_REDEMPTIONS)
                .await?
                .iter()
                .filter(|redemption| {
                    redemption.scope_id == Some(coupon.id)
                        && uuid_of(&redemption.payload, "userId") == Some(user_id)
                })
                .count();
            if i64::try_from(used_by_user).unwrap_or(i64::MAX) >= limit {
                return Ok(invalid(
                    "Bạn đã dùng hết lượt của mã giảm giá này.",
                    "COUPON_PER_USER_LIMIT",
                ));
            }
        }
    }
    let discount = if s(payload, "discountType").unwrap_or("percent") == "fixed" {
        i(payload, "discountValue")
    } else {
        let raw = i128::from(context.amount_vnd) * i128::from(i(payload, "discountValue")) / 100;
        i64::try_from(raw).unwrap_or(i64::MAX)
    };
    let discount = match payload.get("maxDiscountVnd").and_then(Value::as_i64) {
        Some(cap) if cap > 0 => discount.min(cap),
        _ => discount,
    };
    let discount = discount.min(context.amount_vnd.max(0));
    Ok((
        true,
        discount,
        "Mã giảm giá hợp lệ.".to_owned(),
        "COUPON_VALID",
    ))
}

async fn validate_coupon(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<CouponValidateQuery>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let code = query.code.clone().unwrap_or_default();
    let context = CouponContext {
        organization_id: query.organization_id,
        category: query.category.clone(),
        province: query.province.clone(),
        event_date: parse_date(query.event_date.as_deref()),
        amount_vnd: query.amount_vnd.unwrap_or(0),
    };
    match find_coupon(&state, &code, query.organization_id).await? {
        None => Ok(ok(
            &request_id.0,
            json!({
                "valid": false,
                "discountVnd": 0,
                "reason": "Không tìm thấy mã giảm giá này.",
                "reasonCode": "COUPON_NOT_FOUND",
                "coupon": null,
            }),
        )),
        Some(coupon) => {
            let (valid, discount, reason, reason_code) =
                evaluate_coupon(&state, &coupon, principal.user_id, &context).await?;
            Ok(ok(
                &request_id.0,
                json!({
                    "valid": valid,
                    "discountVnd": discount,
                    "reason": reason,
                    "reasonCode": reason_code,
                    "coupon": coupon_view(&coupon),
                }),
            ))
        }
    }
}

async fn redeem_coupon(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let code = s(&body, "code").unwrap_or_default().to_owned();
    let organization_id = uuid_of(&body, "organizationId");
    let context = CouponContext {
        organization_id,
        category: s(&body, "category").map(str::to_owned),
        province: s(&body, "province").map(str::to_owned),
        event_date: parse_date(s(&body, "eventDate")),
        amount_vnd: i(&body, "amountVnd"),
    };
    let mut coupon = find_coupon(&state, &code, organization_id)
        .await?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "COUPON_INVALID",
                "Không tìm thấy mã giảm giá này.",
            )
        })?;
    let (valid, discount, reason, reason_code) =
        evaluate_coupon(&state, &coupon, principal.user_id, &context).await?;
    if !valid {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "COUPON_INVALID",
            reason.clone(),
        )
        .with_details(json!([{ "field": "code", "code": reason_code, "message": reason }])));
    }
    let redemption = create_entity(
        &state,
        COUPON_REDEMPTIONS,
        Some(coupon.id),
        json!({
            "couponId": coupon.id,
            "code": s(&coupon.payload, "code").unwrap_or_default(),
            "userId": principal.user_id,
            "organizationId": organization_id,
            "category": context.category,
            "province": context.province,
            "eventDate": s(&body, "eventDate"),
            "amountVnd": context.amount_vnd,
            "discountVnd": discount,
        }),
    )
    .await?;
    let used = i(&coupon.payload, "usedCount") + 1;
    set(&mut coupon.payload, "usedCount", json!(used));
    let coupon = save_entity(&state, &coupon).await?;
    audit_marketplace(
        &state,
        coupon.scope_id,
        principal.user_id,
        "coupon.redeem",
        "coupon",
        coupon.id,
        json!({ "discountVnd": discount }),
    )
    .await;
    Ok(created(
        &request_id.0,
        json!({
            "valid": true,
            "discountVnd": discount,
            "reason": reason,
            "reasonCode": reason_code,
            "coupon": coupon_view(&coupon),
            "redemptionId": redemption.id,
        }),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmptySlotQuery {
    province: Option<String>,
    category: Option<String>,
    date: Option<String>,
}

async fn empty_slot_offers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<EmptySlotQuery>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let ratings = rating_map(&state).await?;
    let prices = price_map(&state).await?;
    let today = Utc::now().date_naive();
    let date = parse_date(query.date.as_deref());
    let profiles = public_vendors(&state).await?;
    let mut items = Vec::new();
    for coupon in all(&state, COUPONS).await? {
        if s(&coupon.payload, "kind") != Some("empty_slot") || !coupon_is_current(&coupon, today) {
            continue;
        }
        let categories = str_arr(&coupon.payload, "categories");
        if let Some(category) = &query.category {
            if !categories.is_empty() && !norm_contains(&categories, category) {
                continue;
            }
        }
        let provinces = str_arr(&coupon.payload, "provinces");
        if let Some(province) = &query.province {
            if !provinces.is_empty() && !norm_contains(&provinces, province) {
                continue;
            }
        }
        if let Some(date) = date {
            if let Some(from) = parse_date(s(&coupon.payload, "eventDateFrom")) {
                if date < from {
                    continue;
                }
            }
            if let Some(to) = parse_date(s(&coupon.payload, "eventDateTo")) {
                if date > to {
                    continue;
                }
            }
            if !weekday_matches(arr(&coupon.payload, "weekdays"), date) {
                continue;
            }
        }
        let Some(org_id) = coupon.scope_id else {
            continue;
        };
        let Some(profile) = profiles
            .iter()
            .find(|profile| profile.scope_id == Some(org_id))
        else {
            continue;
        };
        items.push(json!({
            "coupon": coupon_view(&coupon),
            "vendor": vendor_card(profile, &ratings, &prices),
        }));
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

// ---------------------------------------------------------------------------
// Combos (#46)
// ---------------------------------------------------------------------------

async fn combo_is_public(state: &AppState, combo: &MarketplaceEntity) -> ApiResult<bool> {
    if s(&combo.payload, "status") != Some("published") || b(&combo.payload, "hidden") {
        return Ok(false);
    }
    // Re-check members at read time: a combo leaves the public list as
    // soon as any member loses verification or is hidden.
    let profiles = all(state, VENDOR_PROFILES).await?;
    for member_id in arr(&combo.payload, "memberOrganizationIds") {
        let Some(org_id) = member_id.as_str().and_then(|raw| Uuid::parse_str(raw).ok()) else {
            return Ok(false);
        };
        let verified = profiles.iter().any(|profile| {
            profile.scope_id == Some(org_id)
                && s(&profile.payload, "status") == Some("verified")
                && !b(&profile.payload, "hidden")
        });
        if !verified {
            return Ok(false);
        }
    }
    Ok(true)
}

async fn list_combos(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    let mut items = Vec::new();
    for combo in all(&state, VENDOR_COMBOS).await? {
        if combo_is_public(&state, &combo).await? {
            items.push(combo_view(&state, &combo).await?);
        }
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn list_org_combos(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let mut items = Vec::new();
    for combo in all(&state, VENDOR_COMBOS).await? {
        if combo.scope_id == Some(organization_id) {
            items.push(combo_view(&state, &combo).await?);
        }
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn create_org_combo(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_fields(&body, &["title"])?;
    let mut member_ids: Vec<Uuid> = arr(&body, "memberOrganizationIds")
        .iter()
        .filter_map(|value| value.as_str().and_then(|raw| Uuid::parse_str(raw).ok()))
        .collect();
    if !member_ids.contains(&organization_id) {
        member_ids.insert(0, organization_id);
    }
    if member_ids.len() < 2 {
        return Err(ApiError::validation(
            "memberOrganizationIds",
            "REQUIRED",
            "Combo cần ít nhất hai nhà cung cấp thành viên.",
        ));
    }
    for member_id in &member_ids {
        if state.store.organization_by_id(*member_id).await?.is_none() {
            return Err(ApiError::validation(
                "memberOrganizationIds",
                "NOT_FOUND",
                "Một nhà cung cấp thành viên không tồn tại.",
            ));
        }
    }
    let shares = arr(&body, "revenueShares").to_vec();
    let total_percent: f64 = shares
        .iter()
        .map(|share| share.get("percent").and_then(Value::as_f64).unwrap_or(0.0))
        .sum();
    if shares.is_empty() || (total_percent - 100.0).abs() > 0.01 {
        return Err(ApiError::validation(
            "revenueShares",
            "SHARES_MUST_SUM_100",
            "Tỷ lệ chia doanh thu của các thành viên phải cộng đúng 100%.",
        ));
    }
    for share in &shares {
        let share_org = uuid_of(share, "organizationId");
        if share_org.is_none_or(|org_id| !member_ids.contains(&org_id)) {
            return Err(ApiError::validation(
                "revenueShares",
                "INVALID_VALUE",
                "Mỗi dòng chia doanh thu phải thuộc một thành viên của combo.",
            ));
        }
    }
    let profiles = all(&state, VENDOR_PROFILES).await?;
    let all_verified = member_ids.iter().all(|member_id| {
        profiles.iter().any(|profile| {
            profile.scope_id == Some(*member_id)
                && s(&profile.payload, "status") == Some("verified")
                && !b(&profile.payload, "hidden")
        })
    });
    let combo = create_entity(
        &state,
        VENDOR_COMBOS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "title": s(&body, "title").unwrap_or_default(),
            "description": s(&body, "description").unwrap_or_default(),
            "category": s(&body, "category").unwrap_or_default(),
            "memberOrganizationIds": member_ids,
            "priceFromVnd": i(&body, "priceFromVnd"),
            "revenueShares": shares,
            // Public only once every member is verified.
            "status": if all_verified { "published" } else { "pending_members" },
            "hidden": false,
            "isDemo": false,
        }),
    )
    .await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_combo.create",
        "vendor_combo",
        combo.id,
        json!({ "status": s(&combo.payload, "status") }),
    )
    .await;
    Ok(created(&request_id.0, combo_view(&state, &combo).await?))
}

// ---------------------------------------------------------------------------
// Guides admin (#52)
// ---------------------------------------------------------------------------

const GUIDE_FIELDS: &[&str] = &[
    "title", "excerpt", "body", "category", "region", "tags", "status",
];

async fn admin_create_guide(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["title", "body"])?;
    require_enum(&body, "status", &["draft", "published"], "draft")?;
    let slug = s(&body, "slug")
        .map(slugify)
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| slugify(s(&body, "title").unwrap_or("cam-nang")));
    let taken = all(&state, GUIDES)
        .await?
        .iter()
        .any(|guide| s(&guide.payload, "slug") == Some(slug.as_str()));
    if taken {
        return Err(ApiError::conflict(
            "SLUG_TAKEN",
            "Đường dẫn (slug) này đã được sử dụng.",
        ));
    }
    let mut payload = json!({});
    merge_patch(&mut payload, &body, GUIDE_FIELDS);
    payload = with_defaults(
        payload,
        &json!({
            "excerpt": "", "category": "", "region": "", "tags": [],
            "status": "draft",
        }),
    );
    set(&mut payload, "slug", json!(slug));
    set(&mut payload, "hidden", json!(false));
    set(&mut payload, "isDemo", json!(false));
    let published_at = if s(&payload, "status") == Some("published") {
        json!(Utc::now())
    } else {
        Value::Null
    };
    set(&mut payload, "publishedAt", published_at);
    let guide = create_entity(&state, GUIDES, None, payload).await?;
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "guide.create",
        "guide",
        guide.id,
        json!({ "slug": s(&guide.payload, "slug") }),
    )
    .await;
    Ok(created(&request_id.0, guide_view(&guide, true)))
}

async fn admin_patch_guide(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(guide_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(&body, "status", &["draft", "published"], "draft")?;
    let mut guide = get_entity(&state, GUIDES, guide_id).await?;
    merge_patch(&mut guide.payload, &body, GUIDE_FIELDS);
    if s(&guide.payload, "status") == Some("published")
        && guide.payload.get("publishedAt").is_none_or(Value::is_null)
    {
        set(&mut guide.payload, "publishedAt", json!(Utc::now()));
    }
    let guide = save_entity(&state, &guide).await?;
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "guide.update",
        "guide",
        guide.id,
        json!({ "status": s(&guide.payload, "status") }),
    )
    .await;
    Ok(ok(&request_id.0, guide_view(&guide, true)))
}

// ---------------------------------------------------------------------------
// Reviews (#42): gated by the completed-booking registry
// ---------------------------------------------------------------------------

async fn create_review(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let rating = i(&body, "rating");
    if !(1..=5).contains(&rating) {
        return Err(ApiError::validation(
            "rating",
            "INVALID_VALUE",
            "Điểm đánh giá phải từ 1 đến 5 sao.",
        ));
    }
    require_fields(&body, &["body"])?;
    // Eligibility gate: a completed-booking registry row for this booking
    // and this couple must exist (GĐ3 populates it on completion).
    let completion = state
        .store
        .marketplace_entity(BOOKING_COMPLETIONS, booking_id)
        .await?
        .filter(|completion| {
            uuid_of(&completion.payload, "coupleUserId") == Some(principal.user_id)
        });
    let Some(completion) = completion else {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "review_not_eligible",
            "Chỉ khách có booking đã hoàn thành mới có thể đánh giá nhà cung cấp.",
        ));
    };
    let organization_id = completion.scope_id.ok_or_else(ApiError::not_found)?;
    let existing = all(&state, REVIEWS)
        .await?
        .into_iter()
        .any(|review| uuid_of(&review.payload, "bookingId") == Some(booking_id));
    if existing {
        return Err(ApiError::conflict(
            "REVIEW_EXISTS",
            "Booking này đã có đánh giá.",
        ));
    }
    let user = state
        .store
        .user_by_id(principal.user_id)
        .await?
        .ok_or_else(ApiError::unauthenticated)?;
    let review = create_entity(
        &state,
        REVIEWS,
        Some(organization_id),
        json!({
            "bookingId": booking_id,
            "organizationId": organization_id,
            "weddingProjectId": completion.payload.get("weddingProjectId").cloned().unwrap_or(Value::Null),
            "coupleUserId": principal.user_id,
            "rating": rating,
            "body": s(&body, "body").unwrap_or_default(),
            "authorName": user.display_name,
            "status": "pending_moderation",
            "reply": null,
            "hidden": false,
        }),
    )
    .await?;
    audit_marketplace(
        &state,
        Some(organization_id),
        principal.user_id,
        "review.create",
        "review",
        review.id,
        json!({ "rating": rating }),
    )
    .await;
    Ok(created(&request_id.0, review_view(&review)))
}

async fn admin_patch_review(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(review_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(
        &body,
        "status",
        &["published", "hidden", "pending_moderation"],
        "",
    )?;
    let status = s(&body, "status").unwrap_or_default().to_owned();
    let mut review = get_entity(&state, REVIEWS, review_id).await?;
    set(&mut review.payload, "status", json!(status));
    set(&mut review.payload, "hidden", json!(status == "hidden"));
    let review = save_entity(&state, &review).await?;
    audit_marketplace(
        &state,
        review.scope_id,
        principal.user_id,
        "review.moderate",
        "review",
        review.id,
        json!({ "status": status }),
    )
    .await;
    Ok(ok(&request_id.0, review_view(&review)))
}

async fn reply_review(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, review_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_fields(&body, &["reply"])?;
    let mut review = get_scoped(&state, REVIEWS, organization_id, review_id).await?;
    set(
        &mut review.payload,
        "reply",
        json!(s(&body, "reply").unwrap_or_default()),
    );
    set(&mut review.payload, "replyAt", json!(Utc::now()));
    let review = save_entity(&state, &review).await?;
    Ok(ok(&request_id.0, review_view(&review)))
}

// ---------------------------------------------------------------------------
// Reports + moderation (#51)
// ---------------------------------------------------------------------------

/// Resolve a report target to (kind, entity). Vendors/freelancers/guides
/// may be addressed by entity id, organization/user scope id, or slug.
async fn resolve_report_target(
    state: &AppState,
    target_type: &str,
    target_id: &str,
) -> ApiResult<(&'static str, MarketplaceEntity)> {
    let (kind, slug_field): (&'static str, Option<&str>) = match target_type {
        "vendor" => (VENDOR_PROFILES, Some("slug")),
        "freelancer" => (FREELANCER_PROFILES, Some("slug")),
        "review" => (REVIEWS, None),
        "guide" => (GUIDES, Some("slug")),
        "message" => (MESSAGES, None),
        _ => {
            return Err(ApiError::validation(
                "targetType",
                "INVALID_VALUE",
                "Loại nội dung bị báo cáo không hợp lệ.",
            ));
        }
    };
    let parsed = Uuid::parse_str(target_id).ok();
    all(state, kind)
        .await?
        .into_iter()
        .find(|entity| {
            parsed.is_some_and(|id| entity.id == id || entity.scope_id == Some(id))
                || slug_field.is_some_and(|field| s(&entity.payload, field) == Some(target_id))
        })
        .map(|entity| (kind, entity))
        .ok_or_else(ApiError::not_found)
}

fn report_view(report: &MarketplaceEntity) -> Value {
    let payload = &report.payload;
    json!({
        "id": report.id,
        "targetType": s(payload, "targetType").unwrap_or_default(),
        "targetId": s(payload, "targetId").unwrap_or_default(),
        "targetEntityId": payload.get("targetEntityId").cloned().unwrap_or(Value::Null),
        "reason": s(payload, "reason").unwrap_or_default(),
        "detail": s(payload, "detail").unwrap_or_default(),
        "reporterUserId": payload.get("reporterUserId").cloned().unwrap_or(Value::Null),
        "status": s(payload, "status").unwrap_or("open"),
        "history": payload.get("history").cloned().unwrap_or_else(|| json!([])),
        "createdAt": report.created_at,
    })
}

async fn create_report(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    ensure_demo_seed(&state).await;
    require_fields(&body, &["targetType", "targetId", "reason"])?;
    let target_type = s(&body, "targetType").unwrap_or_default().to_owned();
    let target_id = s(&body, "targetId").unwrap_or_default().to_owned();
    let (kind, target) = resolve_report_target(&state, &target_type, &target_id).await?;
    let report = create_entity(
        &state,
        CONTENT_REPORTS,
        None,
        json!({
            "targetType": target_type,
            "targetId": target_id,
            "targetKind": kind,
            "targetEntityId": target.id,
            "reason": s(&body, "reason").unwrap_or_default(),
            "detail": s(&body, "detail").unwrap_or_default(),
            "reporterUserId": principal.user_id,
            "status": "open",
            "history": [],
        }),
    )
    .await?;
    Ok(created(&request_id.0, report_view(&report)))
}

async fn admin_list_reports(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut reports = all(&state, CONTENT_REPORTS).await?;
    reports.sort_by_key(|report| {
        (
            s(&report.payload, "status") != Some("open"),
            std::cmp::Reverse(report.created_at),
        )
    });
    let items: Vec<Value> = reports.iter().map(report_view).collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn admin_resolve_report(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(report_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(&body, "action", &["hide", "dismiss", "restore"], "")?;
    let action = s(&body, "action").unwrap_or_default().to_owned();
    let mut report = get_entity(&state, CONTENT_REPORTS, report_id).await?;
    let target_type = s(&report.payload, "targetType")
        .unwrap_or_default()
        .to_owned();
    let target_kind = s(&report.payload, "targetKind")
        .unwrap_or_default()
        .to_owned();
    let target_entity_id = uuid_of(&report.payload, "targetEntityId");
    if action == "hide" || action == "restore" {
        let hide = action == "hide";
        if let Some(target_id) = target_entity_id {
            if let Some(mut target) = state
                .store
                .marketplace_entity(&target_kind, target_id)
                .await?
            {
                set(&mut target.payload, "hidden", json!(hide));
                match target_type.as_str() {
                    "vendor" | "freelancer" => {
                        if hide {
                            set(&mut target.payload, "published", json!(false));
                        } else if s(&target.payload, "status") == Some("verified") {
                            set(&mut target.payload, "published", json!(true));
                        }
                    }
                    "review" => {
                        set(
                            &mut target.payload,
                            "status",
                            json!(if hide { "hidden" } else { "published" }),
                        );
                    }
                    "guide" => {
                        set(
                            &mut target.payload,
                            "status",
                            json!(if hide { "draft" } else { "published" }),
                        );
                    }
                    _ => {}
                }
                save_entity(&state, &target).await?;
            }
        }
    }
    let status = match action.as_str() {
        "dismiss" => "dismissed",
        _ => "resolved",
    };
    set(&mut report.payload, "status", json!(status));
    let mut history = arr(&report.payload, "history").to_vec();
    history.push(json!({
        "action": action,
        "note": s(&body, "note").unwrap_or_default(),
        "adminUserId": principal.user_id,
        "at": Utc::now(),
    }));
    set(&mut report.payload, "history", json!(history));
    let report = save_entity(&state, &report).await?;
    audit_marketplace(
        &state,
        None,
        principal.user_id,
        "content_report.resolve",
        "content_report",
        report.id,
        json!({ "action": action, "targetType": target_type }),
    )
    .await;
    Ok(ok(&request_id.0, report_view(&report)))
}

// ---------------------------------------------------------------------------
// Lead report (#50): computed from real events/leads only
// ---------------------------------------------------------------------------

async fn lead_report(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let profile_views = all(&state, ANALYTICS_EVENTS)
        .await?
        .iter()
        .filter(|event| {
            event.scope_id == Some(organization_id)
                && s(&event.payload, "type") == Some("profile_view")
        })
        .count();
    let leads: Vec<_> = all(&state, VENDOR_LEADS)
        .await?
        .into_iter()
        .filter(|lead| lead.scope_id == Some(organization_id))
        .collect();
    let rfq_count = leads.len();
    let mut responded_count = 0_i64;
    let mut response_minutes_total: i64 = 0;
    for lead in &leads {
        if let Some(responded_at) = parse_datetime(s(&lead.payload, "respondedAt")) {
            responded_count += 1;
            response_minutes_total += (responded_at - lead.created_at).num_minutes().max(0);
        }
    }
    let quote_count = all(&state, VENDOR_QUOTES)
        .await?
        .iter()
        .filter(|quote| quote.scope_id == Some(organization_id))
        .count();
    let response_rate = if rfq_count == 0 {
        Value::Null
    } else {
        let responded = f64::from(i32::try_from(responded_count).unwrap_or(i32::MAX));
        let total = f64::from(i32::try_from(rfq_count).unwrap_or(i32::MAX));
        json!((responded / total * 1000.0).round() / 1000.0)
    };
    let avg_response_hours = if responded_count == 0 {
        Value::Null
    } else {
        let minutes = f64::from(i32::try_from(response_minutes_total).unwrap_or(i32::MAX));
        let responded = f64::from(i32::try_from(responded_count).unwrap_or(i32::MAX));
        json!((minutes / responded / 60.0 * 100.0).round() / 100.0)
    };
    Ok(ok(
        &request_id.0,
        json!({
            "organizationId": organization_id,
            "profileViews": profile_views,
            "rfqCount": rfq_count,
            "respondedCount": responded_count,
            "responseRate": response_rate,
            "quoteCount": quote_count,
            "avgResponseHours": avg_response_hours,
        }),
    ))
}
