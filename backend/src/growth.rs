//! Growth platform (GĐ5, features `#95`-`#112`): vendor `SaaS` subscriptions
//! with enforced limits, labeled sponsored placements, partner/affiliate
//! referrals with attribution + clawback, co-funded platform campaigns,
//! a local rule-based assistant (no external AI provider, never invents
//! prices), public API keys + signed webhooks, integration adapters,
//! anonymized market analytics, post-wedding care, concierge queue,
//! vi/en dictionary, custom-domain storefront config, loyalty points,
//! partner offers (insurance/honeymoon/lodging/gifts), advanced platform
//! admin (fraud signals, executive report, feature flags), data export
//! and account-deletion workflow, push-subscription registry.
//!
//! Prices, commission percents and plan limits below are ASSUMED defaults
//! (admin-configurable through the plan/campaign endpoints) because
//! pricing is an open product decision; every payload that carries them
//! is labeled `priceAssumed: true` / "chưa chốt". External-platform
//! completion (Web Push sending, Zalo OA client, custom-domain
//! lifecycle, insurance requests) lives in `platform_ext`; without real
//! credentials/partners those paths stay `configured_unverified` /
//! `pending_partner` — nothing fakes a live connection.

use crate::audit;
use crate::auth::{hash_token, AuthUser};
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::{MarketplaceEntity, PlanningEntity};
use crate::notifications;
use crate::rbac::{Principal, ROLE_PLATFORM_ADMIN, ROLE_VENDOR_MANAGER, ROLE_VENDOR_OWNER};
use crate::routes::RequestId;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

const PLANS: &str = "subscription_plans";
const SUBSCRIPTIONS: &str = "org_subscriptions";
const SUB_INVOICES: &str = "subscription_invoices";
const SPONSORED: &str = "sponsored_placements";
const REF_CODES: &str = "referral_codes";
const REF_ATTRIBUTIONS: &str = "referral_attributions";
const PARTNER_COMMISSIONS: &str = "partner_commissions";
const CAMPAIGNS: &str = "platform_campaigns";
const CAMPAIGN_OPTINS: &str = "campaign_optins";
const CAMPAIGN_REDEMPTIONS: &str = "campaign_redemptions";
const AI_SUGGESTIONS: &str = "ai_suggestions";
const API_KEYS: &str = "api_keys";
const WEBHOOK_ENDPOINTS: &str = "webhook_endpoints";
const WEBHOOK_DELIVERIES: &str = "webhook_deliveries";
const INTEGRATIONS: &str = "integration_connections";
const CONCIERGE: &str = "concierge_requests";
const STOREFRONTS: &str = "storefronts";
const LOYALTY_ACCOUNTS: &str = "loyalty_accounts";
const LOYALTY_ENTRIES: &str = "loyalty_entries";
const PARTNER_OFFERS: &str = "partner_offers";
const PARTNER_OFFER_LEADS: &str = "partner_offer_leads";
const FRAUD_SIGNALS: &str = "fraud_signals";
const FEATURE_FLAGS: &str = "feature_flags";
const DELETION_REQUESTS: &str = "account_deletion_requests";
const PUSH_SUBSCRIPTIONS: &str = "push_subscriptions";
const POST_WEDDING: &str = "post_wedding_actions";
// Existing kinds read for integration.
const BOOKINGS: &str = "bookings";
const VENDOR_LEADS: &str = "vendor_leads";
const SERVICE_PACKAGES: &str = "service_packages";
const COUPONS: &str = "coupons";
const COUPON_REDEMPTIONS: &str = "coupon_redemptions";
const REVIEWS: &str = "reviews";
const RECEIVABLES: &str = "receivables";
const RESOURCES: &str = "bookable_resources";
const RESERVATIONS: &str = "resource_reservations";

const MANAGERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER];
const OWNER: &[&str] = &[ROLE_VENDOR_OWNER];

/// Assumed defaults (open pricing decision — admin can override plans).
const TRIAL_DAYS: i64 = 14;
const GRACE_DAYS: i64 = 7;
const ATTRIBUTION_WINDOW_DAYS: i64 = 90;
const DEFAULT_REFERRAL_COMMISSION_PERCENT: f64 = 5.0;
const SPONSORED_COST_PER_CLICK_VND: i64 = 5_000;
const LOYALTY_VND_PER_POINT: i64 = 100_000;
const LOYALTY_POINT_VALUE_VND: i64 = 1_000;
const ANALYTICS_MIN_GROUP: usize = 3;
const API_RATE_LIMIT_PER_MINUTE: usize = 120;

pub fn router() -> Router<AppState> {
    Router::new()
        // #95 subscriptions
        .route("/api/v1/subscription-plans", get(list_plans))
        .route("/api/v1/admin/subscription-plans", post(upsert_plan))
        .route(
            "/api/v1/organizations/{id}/subscription",
            get(get_subscription).post(subscribe),
        )
        .route(
            "/api/v1/organizations/{id}/subscription/cancel",
            post(cancel_subscription),
        )
        .route(
            "/api/v1/organizations/{id}/subscription/invoices",
            get(list_sub_invoices),
        )
        .route(
            "/api/v1/admin/organizations/{id}/subscription/status",
            post(admin_subscription_status),
        )
        // #96 sponsored placements
        .route("/api/v1/marketplace/sponsored", get(public_sponsored))
        .route(
            "/api/v1/organizations/{id}/sponsored-placements",
            get(list_sponsored).post(create_sponsored),
        )
        .route(
            "/api/v1/admin/sponsored-placements",
            post(admin_create_sponsored),
        )
        .route(
            "/api/v1/admin/sponsored-placements/{placement_id}/decide",
            post(decide_sponsored),
        )
        .route(
            "/api/v1/sponsored-placements/{placement_id}/impression",
            post(sponsored_impression),
        )
        .route(
            "/api/v1/sponsored-placements/{placement_id}/click",
            post(sponsored_click),
        )
        // #97 partner / affiliate
        .route(
            "/api/v1/partner/referral-codes",
            get(list_referral_codes).post(create_referral_code),
        )
        .route("/api/v1/referrals/claim", post(claim_referral))
        .route("/api/v1/partner/commissions", get(list_partner_commissions))
        .route(
            "/api/v1/partner/commissions/accrue",
            post(accrue_partner_commission),
        )
        .route("/api/v1/partner/payouts", get(partner_payouts))
        .route("/api/v1/partner/statement", get(partner_statement))
        .route(
            "/api/v1/admin/partner-commissions/{commission_id}/clawback",
            post(clawback_commission),
        )
        .route(
            "/api/v1/admin/partner-commissions/{commission_id}/approve",
            post(approve_commission),
        )
        // #98 platform campaigns
        .route("/api/v1/platform-campaigns", get(list_campaigns))
        .route("/api/v1/admin/platform-campaigns", post(create_campaign))
        .route(
            "/api/v1/organizations/{id}/platform-campaigns/{campaign_id}/opt-in",
            post(campaign_opt_in),
        )
        .route(
            "/api/v1/platform-campaigns/{campaign_id}/redeem",
            post(campaign_redeem),
        )
        // #99/#100 local assistant
        .route("/api/v1/ai/assistant/messages", post(ai_assistant))
        .route("/api/v1/ai/import-suggestions", post(ai_suggestion))
        .route(
            "/api/v1/ai/import-suggestions/{suggestion_id}/approve",
            post(approve_suggestion),
        )
        .route(
            "/api/v1/ai/import-suggestions/{suggestion_id}/reject",
            post(reject_suggestion),
        )
        // #102 public API + webhooks
        .route(
            "/api/v1/organizations/{id}/api-keys",
            get(list_api_keys).post(create_api_key),
        )
        .route(
            "/api/v1/organizations/{id}/api-keys/{key_id}",
            delete(revoke_api_key),
        )
        .route(
            "/api/v1/organizations/{id}/webhook-endpoints",
            get(list_webhook_endpoints).post(create_webhook_endpoint),
        )
        .route(
            "/api/v1/organizations/{id}/webhook-endpoints/{endpoint_id}/test",
            post(test_webhook_endpoint),
        )
        .route(
            "/api/v1/organizations/{id}/webhook-deliveries",
            get(list_webhook_deliveries),
        )
        .route(
            "/api/v1/organizations/{id}/webhook-deliveries/{delivery_id}/retry",
            post(retry_webhook_delivery),
        )
        .route("/api/v1/public-api/v1/organization", get(public_api_org))
        .route("/api/v1/public-api/v1/bookings", get(public_api_bookings))
        .route("/api/v1/openapi.json", get(openapi_doc))
        // #103 integrations
        .route(
            "/api/v1/organizations/{id}/integrations",
            get(list_integrations),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/{provider}/connect",
            post(connect_integration),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/calendar.ics",
            get(calendar_ics),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/accounting.csv",
            get(accounting_csv),
        )
        // #104 market analytics
        .route("/api/v1/admin/market-analytics", get(market_analytics))
        .route("/api/v1/market-insights", get(market_insights))
        // #105 post-wedding
        .route(
            "/api/v1/wedding-projects/{project_id}/post-wedding/thank-you",
            post(post_wedding_thank_you),
        )
        .route("/api/v1/me/post-wedding", get(my_post_wedding))
        // #106 concierge
        .route("/api/v1/concierge/requests", post(create_concierge))
        .route("/api/v1/me/concierge/requests", get(my_concierge))
        .route("/api/v1/admin/concierge/requests", get(admin_concierge))
        .route(
            "/api/v1/admin/concierge/requests/{request_id}/assign",
            post(assign_concierge),
        )
        .route(
            "/api/v1/admin/concierge/requests/{request_id}/review",
            post(review_concierge),
        )
        // #107 i18n
        .route("/api/v1/i18n/{locale}", get(i18n_dictionary))
        // #108 storefront
        .route(
            "/api/v1/organizations/{id}/storefront",
            get(get_storefront).put(put_storefront),
        )
        .route("/api/v1/storefront/resolve", get(resolve_storefront))
        // #109 loyalty
        .route("/api/v1/me/loyalty", get(my_loyalty))
        .route("/api/v1/me/loyalty/redeem", post(redeem_loyalty))
        .route("/api/v1/admin/loyalty/accrue", post(accrue_loyalty))
        // #110/#111 partner offers
        .route("/api/v1/partner-offers", get(list_partner_offers))
        .route("/api/v1/admin/partner-offers", post(create_partner_offer))
        .route(
            "/api/v1/partner-offers/{offer_id}/lead",
            post(partner_offer_lead),
        )
        // #112 platform admin
        .route("/api/v1/admin/overview", get(admin_overview))
        .route("/api/v1/admin/fraud-signals", get(list_fraud_signals))
        .route(
            "/api/v1/admin/fraud-signals/{signal_id}/decide",
            post(decide_fraud_signal),
        )
        .route("/api/v1/admin/executive-report", get(executive_report))
        .route(
            "/api/v1/admin/feature-flags",
            get(get_feature_flags).put(put_feature_flags),
        )
        .route("/api/v1/admin/audit-logs", get(admin_audit_logs))
        // Data export / deletion workflow + push registry (#101)
        .route("/api/v1/me/data-export", get(data_export))
        .route(
            "/api/v1/me/account-deletion-request",
            post(request_account_deletion),
        )
        .route(
            "/api/v1/admin/account-deletion-requests",
            get(list_deletion_requests),
        )
        .route(
            "/api/v1/admin/account-deletion-requests/{request_id}/approve",
            post(approve_deletion_request),
        )
        .route(
            "/api/v1/me/push-subscriptions",
            get(list_push_subscriptions).post(create_push_subscription),
        )
        .route(
            "/api/v1/me/push-subscriptions/{subscription_id}",
            delete(delete_push_subscription),
        )
}

// ---------------------------------------------------------------------------
// Helpers (same conventions as vendor_ops.rs)
// ---------------------------------------------------------------------------

fn s<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload.get(key).and_then(Value::as_str)
}
fn i(payload: &Value, key: &str) -> i64 {
    payload.get(key).and_then(Value::as_i64).unwrap_or(0)
}
fn f(payload: &Value, key: &str) -> f64 {
    payload.get(key).and_then(Value::as_f64).unwrap_or(0.0)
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
fn uuid_of(payload: &Value, key: &str) -> Option<Uuid> {
    s(payload, key).and_then(|raw| Uuid::parse_str(raw).ok())
}
fn set(payload: &mut Value, key: &str, value: Value) {
    if let Some(object) = payload.as_object_mut() {
        object.insert(key.to_owned(), value);
    }
}
fn inc(payload: &mut Value, key: &str, delta: i64) {
    let next = i(payload, key) + delta;
    set(payload, key, json!(next));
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
    if allowed.contains(&s(payload, field).unwrap_or(default)) {
        Ok(())
    } else {
        Err(ApiError::validation(
            field,
            "INVALID_VALUE",
            "Giá trị không hợp lệ.",
        ))
    }
}
fn parse_datetime(raw: Option<&str>) -> Option<DateTime<Utc>> {
    let raw = raw?;
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|value| value.with_timezone(&Utc))
        .or_else(|| {
            NaiveDate::parse_from_str(&raw[..raw.len().min(10)], "%Y-%m-%d")
                .ok()
                .and_then(|date| date.and_hms_opt(0, 0, 0))
                .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc))
        })
}
fn percent_of(amount_vnd: i64, percent: f64) -> i64 {
    let amount: f64 = amount_vnd.to_string().parse().unwrap_or(0.0);
    format!("{:.0}", (amount * percent / 100.0).round())
        .parse()
        .unwrap_or(0)
}
async fn all(state: &AppState, kind: &str) -> ApiResult<Vec<MarketplaceEntity>> {
    state.store.marketplace_entities(kind).await
}
async fn scoped(state: &AppState, kind: &str, scope_id: Uuid) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(all(state, kind)
        .await?
        .into_iter()
        .filter(|e| e.scope_id == Some(scope_id))
        .collect())
}
async fn create_entity(
    state: &AppState,
    kind: &str,
    scope_id: Option<Uuid>,
    payload: Value,
) -> ApiResult<MarketplaceEntity> {
    let now = Utc::now();
    state
        .store
        .put_marketplace_entity(MarketplaceEntity {
            kind: kind.to_owned(),
            id: Uuid::new_v4(),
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
fn entity_view(entity: &MarketplaceEntity) -> Value {
    let mut view = entity.payload.clone();
    if let Some(object) = view.as_object_mut() {
        object.insert("id".to_owned(), json!(entity.id));
        object.insert("createdAt".to_owned(), json!(entity.created_at));
        object.insert("updatedAt".to_owned(), json!(entity.updated_at));
        for secret in ["keyHash", "secret", "tokenHash", "config"] {
            object.remove(secret);
        }
    }
    view
}
fn items_view(entities: &[MarketplaceEntity]) -> Value {
    json!({ "items": entities.iter().map(entity_view).collect::<Vec<_>>() })
}
async fn audit_op(
    state: &AppState,
    org_id: Option<Uuid>,
    actor: Uuid,
    action: &str,
    kind: &str,
    id: Uuid,
) {
    audit::record(
        state,
        org_id,
        Some(actor),
        action,
        kind,
        Some(id.to_string()),
        json!({}),
    )
    .await;
}
fn require_org_roles(principal: &Principal, org_id: Uuid, roles: &[&str]) -> ApiResult<()> {
    match principal.role_in_org(org_id) {
        Some(role) if roles.contains(&role) => Ok(()),
        Some(_) => Err(ApiError::forbidden()),
        None => Err(ApiError::not_a_member()),
    }
}
fn is_admin(principal: &Principal) -> bool {
    principal.platform_role.as_deref() == Some(ROLE_PLATFORM_ADMIN)
}
fn require_admin(principal: &Principal) -> ApiResult<()> {
    if is_admin(principal) {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}
fn query_str<'a>(query: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    query.get(key).map(String::as_str).filter(|v| !v.is_empty())
}
fn random_code(prefix: &str) -> String {
    let raw = Uuid::new_v4().simple().to_string().to_uppercase();
    format!("{prefix}-{}", &raw[..8])
}

// ---------------------------------------------------------------------------
// #95 Subscription plans, limits, billing records
// ---------------------------------------------------------------------------

fn default_plans() -> Vec<Value> {
    // Assumed prices/limits — pricing is an open decision (chưa chốt);
    // admin overrides via POST /admin/subscription-plans.
    vec![
        json!({"code":"starter","name":"Starter","audience":"vendor","priceVnd":199_000,"priceAssumed":true,"billingPeriod":"monthly","limits":{"branches":1,"staff":5,"listings":3,"leadsPerMonth":30},"features":["crm","calendar","quotes"]}),
        json!({"code":"growth","name":"Growth","audience":"vendor","priceVnd":499_000,"priceAssumed":true,"billingPeriod":"monthly","limits":{"branches":3,"staff":20,"listings":10,"leadsPerMonth":150},"features":["crm","calendar","quotes","sponsored","api"]}),
        json!({"code":"pro","name":"Pro","audience":"vendor","priceVnd":999_000,"priceAssumed":true,"billingPeriod":"monthly","limits":{"branches":10,"staff":100,"listings":50,"leadsPerMonth":1000},"features":["crm","calendar","quotes","sponsored","api","storefront"]}),
        json!({"code":"couple-premium","name":"Cặp đôi Premium","audience":"couple","priceVnd":299_000,"priceAssumed":true,"billingPeriod":"one_time","limits":{"projects":3,"guests":1000},"features":["website","rsvp","seating"]}),
    ]
}

async fn plan_catalog(state: &AppState) -> ApiResult<Vec<Value>> {
    let mut plans = default_plans();
    for stored in all(state, PLANS).await? {
        let code = s(&stored.payload, "code").unwrap_or_default().to_owned();
        plans.retain(|p| s(p, "code") != Some(code.as_str()));
        plans.push(stored.payload);
    }
    Ok(plans)
}

async fn list_plans(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        json!({ "items": plan_catalog(&state).await?, "priceNote": "Giá giả định — chưa chốt" }),
    ))
}

async fn upsert_plan(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["code", "name"])?;
    let code = s(&body, "code").unwrap_or_default().trim().to_lowercase();
    let existing = all(&state, PLANS)
        .await?
        .into_iter()
        .find(|p| s(&p.payload, "code") == Some(code.as_str()));
    let mut payload = body.clone();
    set(&mut payload, "code", json!(code));
    if payload.get("priceAssumed").is_none() {
        set(&mut payload, "priceAssumed", json!(true));
    }
    let entity = match existing {
        Some(mut entity) => {
            entity.payload = payload;
            save_entity(&state, &entity).await?
        }
        None => create_entity(&state, PLANS, None, payload).await?,
    };
    audit_op(
        &state,
        None,
        principal.user_id,
        "plan.upserted",
        PLANS,
        entity.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn org_subscription(state: &AppState, org_id: Uuid) -> ApiResult<Option<MarketplaceEntity>> {
    Ok(scoped(state, SUBSCRIPTIONS, org_id)
        .await?
        .into_iter()
        .next())
}

/// Effective status with trial/grace expiry applied on read.
fn effective_status(sub: &Value) -> String {
    let status = s(sub, "status").unwrap_or("active").to_owned();
    let now = Utc::now();
    match status.as_str() {
        "trial" if parse_datetime(s(sub, "trialEndsAt")).is_some_and(|end| end < now) => {
            "past_due".to_owned()
        }
        "past_due" if parse_datetime(s(sub, "graceEndsAt")).is_some_and(|end| end < now) => {
            "suspended".to_owned()
        }
        "active" if parse_datetime(s(sub, "currentPeriodEnd")).is_some_and(|end| end < now) => {
            "past_due".to_owned()
        }
        _ => status,
    }
}

async fn usage_of(state: &AppState, org_id: Uuid) -> ApiResult<Value> {
    let branches = state.store.branches_of_org(org_id).await?.len();
    let staff = scoped(state, "staff_profiles", org_id).await?.len();
    let listings = scoped(state, SERVICE_PACKAGES, org_id).await?.len();
    let month_start = Utc::now() - Duration::days(30);
    let leads = scoped(state, VENDOR_LEADS, org_id)
        .await?
        .iter()
        .filter(|lead| lead.created_at >= month_start)
        .count();
    Ok(json!({
        "branches": branches, "staff": staff, "listings": listings,
        "leadsThisMonth": leads,
    }))
}

async fn subscription_view(state: &AppState, org_id: Uuid) -> ApiResult<Value> {
    let usage = usage_of(state, org_id).await?;
    match org_subscription(state, org_id).await? {
        None => Ok(json!({
            "organizationId": org_id, "plan": Value::Null, "status": "none",
            "usage": usage, "limits": Value::Null,
            "note": "Chưa đăng ký gói; giới hạn chưa áp dụng cho tổ chức cũ.",
        })),
        Some(sub) => {
            let plan_code = s(&sub.payload, "planCode").unwrap_or_default().to_owned();
            let plan = plan_catalog(state)
                .await?
                .into_iter()
                .find(|p| s(p, "code") == Some(plan_code.as_str()));
            let mut view = entity_view(&sub);
            set(&mut view, "status", json!(effective_status(&sub.payload)));
            set(&mut view, "plan", plan.clone().unwrap_or(Value::Null));
            set(
                &mut view,
                "limits",
                plan.as_ref()
                    .and_then(|p| p.get("limits").cloned())
                    .unwrap_or(Value::Null),
            );
            set(&mut view, "usage", usage);
            Ok(view)
        }
    }
}

async fn get_subscription(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(&request_id.0, subscription_view(&state, org_id).await?))
}

async fn subscribe(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    require_fields(&body, &["planCode"])?;
    let plan_code = s(&body, "planCode").unwrap_or_default().to_owned();
    let plan = plan_catalog(&state)
        .await?
        .into_iter()
        .find(|p| s(p, "code") == Some(plan_code.as_str()))
        .ok_or_else(|| {
            ApiError::validation("planCode", "INVALID_VALUE", "Gói thuê bao không tồn tại.")
        })?;
    let now = Utc::now();
    let existing = org_subscription(&state, org_id).await?;
    let want_trial = b(&body, "trial") && existing.is_none();
    let status = if want_trial { "trial" } else { "active" };
    let payload = json!({
        "organizationId": org_id, "planCode": plan_code, "status": status,
        "trialEndsAt": if want_trial { json!(now + Duration::days(TRIAL_DAYS)) } else { Value::Null },
        "currentPeriodStart": now,
        "currentPeriodEnd": now + Duration::days(30),
        "graceEndsAt": now + Duration::days(30 + GRACE_DAYS),
        "cancelAtPeriodEnd": false,
        "priceVnd": i(&plan, "priceVnd"), "priceAssumed": true,
    });
    let sub = match existing {
        Some(mut entity) => {
            entity.payload = payload;
            save_entity(&state, &entity).await?
        }
        None => create_entity(&state, SUBSCRIPTIONS, Some(org_id), payload).await?,
    };
    // Billing record (invoice) — no payment gateway is wired; the record
    // is issued/unpaid until platform billing is decided.
    create_entity(
        &state,
        SUB_INVOICES,
        Some(org_id),
        json!({
            "organizationId": org_id, "subscriptionId": sub.id,
            "planCode": s(&sub.payload, "planCode").unwrap_or_default(),
            "amountVnd": if want_trial { 0 } else { i(&plan, "priceVnd") },
            "priceAssumed": true, "status": if want_trial { "trial" } else { "issued" },
            "issuedAt": now, "dueAt": now + Duration::days(7),
        }),
    )
    .await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "subscription.changed",
        SUBSCRIPTIONS,
        sub.id,
    )
    .await;
    Ok(created(
        &request_id.0,
        subscription_view(&state, org_id).await?,
    ))
}

async fn cancel_subscription(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let mut sub = org_subscription(&state, org_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    set(&mut sub.payload, "cancelAtPeriodEnd", json!(true));
    set(&mut sub.payload, "status", json!("cancelled"));
    save_entity(&state, &sub).await?;
    Ok(ok(&request_id.0, subscription_view(&state, org_id).await?))
}

async fn list_sub_invoices(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, SUB_INVOICES, org_id).await?),
    ))
}

async fn admin_subscription_status(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(
        &body,
        "status",
        &["trial", "active", "past_due", "suspended", "cancelled"],
        "active",
    )?;
    let mut sub = org_subscription(&state, org_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let status = s(&body, "status").unwrap_or("active").to_owned();
    if status == "past_due" {
        set(
            &mut sub.payload,
            "graceEndsAt",
            json!(Utc::now() + Duration::days(GRACE_DAYS)),
        );
    }
    set(&mut sub.payload, "status", json!(status));
    save_entity(&state, &sub).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "subscription.status",
        SUBSCRIPTIONS,
        sub.id,
    )
    .await;
    Ok(ok(&request_id.0, subscription_view(&state, org_id).await?))
}

/// Enforce a plan limit before creating one more unit of `resource`
/// ("branches" | "staff" | "listings" | "leadsPerMonth"). Organizations
/// without a subscription keep legacy behaviour (no limit) so existing
/// tenants are not broken; suspended subscriptions block creation.
pub async fn ensure_plan_capacity(state: &AppState, org_id: Uuid, resource: &str) -> ApiResult<()> {
    let Some(sub) = org_subscription(state, org_id).await? else {
        return Ok(());
    };
    let status = effective_status(&sub.payload);
    if status == "suspended" || status == "cancelled" {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "SUBSCRIPTION_SUSPENDED",
            "Gói thuê bao đang bị tạm khóa, vui lòng gia hạn để tiếp tục.",
        ));
    }
    let plan_code = s(&sub.payload, "planCode").unwrap_or_default().to_owned();
    let Some(plan) = plan_catalog(state)
        .await?
        .into_iter()
        .find(|p| s(p, "code") == Some(plan_code.as_str()))
    else {
        return Ok(());
    };
    let limit = plan.get("limits").map_or(0, |limits| i(limits, resource));
    if limit <= 0 {
        return Ok(());
    }
    let usage = usage_of(state, org_id).await?;
    let used = match resource {
        "leadsPerMonth" => i(&usage, "leadsThisMonth"),
        other => i(&usage, other),
    };
    if used >= limit {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "PLAN_LIMIT_REACHED",
            "Đã đạt giới hạn của gói thuê bao hiện tại, vui lòng nâng gói.",
        )
        .with_details(json!({ "resource": resource, "limit": limit, "used": used })));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// #96 Sponsored placements (labeled, separate from quality ranking)
// ---------------------------------------------------------------------------

fn sponsored_active(payload: &Value) -> bool {
    if s(payload, "status") != Some("active") {
        return false;
    }
    let now = Utc::now();
    let started = parse_datetime(s(payload, "startsAt")).is_none_or(|t| t <= now);
    let not_ended = parse_datetime(s(payload, "endsAt")).is_none_or(|t| t >= now);
    let budget = i(payload, "budgetVnd");
    let spent = i(payload, "spentVnd");
    started && not_ended && (budget <= 0 || spent < budget)
}

async fn public_sponsored(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    let placement = query_str(&query, "placement").unwrap_or("search_top");
    let items: Vec<Value> = all(&state, SPONSORED)
        .await?
        .iter()
        .filter(|e| sponsored_active(&e.payload))
        .filter(|e| s(&e.payload, "placement").unwrap_or("search_top") == placement)
        .map(|e| {
            let mut view = entity_view(e);
            set(&mut view, "sponsored", json!(true));
            set(&mut view, "label", json!("Quảng cáo"));
            view
        })
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

fn sponsored_payload(org_id: Option<Uuid>, body: &Value, status: &str) -> Value {
    json!({
        "organizationId": org_id,
        "placement": s(body, "placement").unwrap_or("search_top"),
        "title": s(body, "title").unwrap_or_default(),
        "vendorSlug": s(body, "vendorSlug").unwrap_or_default(),
        "categoryCode": s(body, "categoryCode").unwrap_or_default(),
        "provinceCode": s(body, "provinceCode").unwrap_or_default(),
        "startsAt": body.get("startsAt").cloned().unwrap_or(Value::Null),
        "endsAt": body.get("endsAt").cloned().unwrap_or(Value::Null),
        "budgetVnd": i(body, "budgetVnd"),
        "costPerClickVnd": if i(body, "costPerClickVnd") > 0 { i(body, "costPerClickVnd") } else { SPONSORED_COST_PER_CLICK_VND },
        "priceAssumed": true, "spentVnd": 0, "impressions": 0, "clicks": 0,
        "status": status, "sponsored": true, "label": "Quảng cáo",
    })
}

async fn create_sponsored(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["title"])?;
    let entity = create_entity(
        &state,
        SPONSORED,
        Some(org_id),
        sponsored_payload(Some(org_id), &body, "pending_review"),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn admin_create_sponsored(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["title"])?;
    let org_id = uuid_of(&body, "organizationId");
    let entity = create_entity(
        &state,
        SPONSORED,
        org_id,
        sponsored_payload(org_id, &body, "active"),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_sponsored(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, SPONSORED, org_id).await?),
    ))
}

async fn decide_sponsored(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(placement_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(
        &body,
        "decision",
        &["approve", "reject", "pause"],
        "approve",
    )?;
    let mut entity = get_entity(&state, SPONSORED, placement_id).await?;
    let status = match s(&body, "decision").unwrap_or("approve") {
        "reject" => "rejected",
        "pause" => "paused",
        _ => "active",
    };
    set(&mut entity.payload, "status", json!(status));
    let entity = save_entity(&state, &entity).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn sponsored_event(state: &AppState, placement_id: Uuid, click: bool) -> ApiResult<Value> {
    let mut entity = get_entity(state, SPONSORED, placement_id).await?;
    if !sponsored_active(&entity.payload) {
        return Err(ApiError::conflict(
            "PLACEMENT_INACTIVE",
            "Vị trí quảng cáo không còn hoạt động.",
        ));
    }
    if click {
        inc(&mut entity.payload, "clicks", 1);
        let spent = i(&entity.payload, "spentVnd") + i(&entity.payload, "costPerClickVnd");
        set(&mut entity.payload, "spentVnd", json!(spent));
        if i(&entity.payload, "budgetVnd") > 0 && spent >= i(&entity.payload, "budgetVnd") {
            set(&mut entity.payload, "status", json!("budget_exhausted"));
        }
    } else {
        inc(&mut entity.payload, "impressions", 1);
    }
    let entity = save_entity(state, &entity).await?;
    Ok(entity_view(&entity))
}

async fn sponsored_impression(
    State(state): State<AppState>,
    Path(placement_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        sponsored_event(&state, placement_id, false).await?,
    ))
}

async fn sponsored_click(
    State(state): State<AppState>,
    Path(placement_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        sponsored_event(&state, placement_id, true).await?,
    ))
}

// ---------------------------------------------------------------------------
// #97 Partner / affiliate referrals
// ---------------------------------------------------------------------------

async fn create_referral_code(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let code = s(&body, "code")
        .map(|raw| raw.trim().to_uppercase())
        .filter(|raw| raw.len() >= 4)
        .unwrap_or_else(|| random_code("WH"));
    if all(&state, REF_CODES)
        .await?
        .iter()
        .any(|e| s(&e.payload, "code") == Some(code.as_str()))
    {
        return Err(ApiError::conflict(
            "REFERRAL_CODE_TAKEN",
            "Mã giới thiệu này đã tồn tại.",
        ));
    }
    let entity = create_entity(
        &state,
        REF_CODES,
        Some(principal.user_id),
        json!({
            "partnerUserId": principal.user_id, "code": code,
            "label": s(&body, "label").unwrap_or_default(),
            "link": format!("/dang-ky?ref={code}"),
            "qrPayload": format!("wedding-hub:referral:{code}"),
            "attributionWindowDays": ATTRIBUTION_WINDOW_DAYS,
            "commissionPercent": if f(&body, "commissionPercent") > 0.0 { f(&body, "commissionPercent") } else { DEFAULT_REFERRAL_COMMISSION_PERCENT },
            "priceAssumed": true, "active": true, "claims": 0,
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_referral_codes(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, REF_CODES, principal.user_id).await?),
    ))
}

async fn claim_referral(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["code"])?;
    let code = s(&body, "code").unwrap_or_default().trim().to_uppercase();
    let mut referral = all(&state, REF_CODES)
        .await?
        .into_iter()
        .find(|e| s(&e.payload, "code") == Some(code.as_str()) && b(&e.payload, "active"))
        .ok_or_else(ApiError::not_found)?;
    let partner_id = referral.scope_id.ok_or_else(ApiError::not_found)?;
    if partner_id == principal.user_id {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "SELF_REFERRAL",
            "Không thể tự giới thiệu chính mình.",
        ));
    }
    if scoped(&state, REF_ATTRIBUTIONS, principal.user_id)
        .await?
        .iter()
        .any(|e| s(&e.payload, "status") == Some("active"))
    {
        return Err(ApiError::conflict(
            "ALREADY_ATTRIBUTED",
            "Tài khoản đã được ghi nhận giới thiệu trước đó.",
        ));
    }
    let now = Utc::now();
    let attribution = create_entity(
        &state,
        REF_ATTRIBUTIONS,
        Some(principal.user_id),
        json!({
            "referredUserId": principal.user_id, "partnerUserId": partner_id,
            "code": code, "status": "active", "claimedAt": now,
            "expiresAt": now + Duration::days(ATTRIBUTION_WINDOW_DAYS),
        }),
    )
    .await?;
    inc(&mut referral.payload, "claims", 1);
    save_entity(&state, &referral).await?;
    Ok(created(&request_id.0, entity_view(&attribution)))
}

async fn accrue_partner_commission(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["bookingId"])?;
    let booking_id = uuid_of(&body, "bookingId").ok_or_else(ApiError::not_found)?;
    let booking = get_entity(&state, BOOKINGS, booking_id).await?;
    let org_id = booking.scope_id.ok_or_else(ApiError::not_found)?;
    if !is_admin(&principal) {
        require_org_roles(&principal, org_id, MANAGERS)?;
    }
    if all(&state, PARTNER_COMMISSIONS).await?.iter().any(|e| {
        uuid_of(&e.payload, "bookingId") == Some(booking_id)
            && s(&e.payload, "status") != Some("clawed_back")
    }) {
        return Err(ApiError::conflict(
            "COMMISSION_EXISTS",
            "Hoa hồng cho booking này đã được ghi nhận.",
        ));
    }
    let couple_id = uuid_of(&booking.payload, "coupleUserId").ok_or_else(ApiError::not_found)?;
    let attribution = scoped(&state, REF_ATTRIBUTIONS, couple_id)
        .await?
        .into_iter()
        .find(|e| {
            s(&e.payload, "status") == Some("active")
                && parse_datetime(s(&e.payload, "expiresAt")).is_none_or(|end| end >= Utc::now())
        })
        .ok_or_else(|| {
            ApiError::conflict(
                "NO_ATTRIBUTION",
                "Khách hàng không có ghi nhận giới thiệu còn hiệu lực.",
            )
        })?;
    let partner_id =
        uuid_of(&attribution.payload, "partnerUserId").ok_or_else(ApiError::not_found)?;
    let percent = if f(&body, "commissionPercent") > 0.0 {
        f(&body, "commissionPercent")
    } else {
        DEFAULT_REFERRAL_COMMISSION_PERCENT
    };
    let amount = percent_of(i(&booking.payload, "totalVnd"), percent);
    let entity = create_entity(
        &state,
        PARTNER_COMMISSIONS,
        Some(partner_id),
        json!({
            "partnerUserId": partner_id, "bookingId": booking_id,
            "organizationId": org_id, "referredUserId": couple_id,
            "bookingTotalVnd": i(&booking.payload, "totalVnd"),
            "commissionPercent": percent, "priceAssumed": true,
            "amountVnd": amount, "status": "pending",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_partner_commissions(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, PARTNER_COMMISSIONS, principal.user_id).await?),
    ))
}

fn commission_totals(items: &[MarketplaceEntity]) -> Value {
    let sum = |status: &str| {
        items
            .iter()
            .filter(|e| s(&e.payload, "status") == Some(status))
            .map(|e| i(&e.payload, "amountVnd"))
            .sum::<i64>()
    };
    json!({
        "pendingVnd": sum("pending"), "approvedVnd": sum("approved"),
        "paidVnd": sum("paid"), "clawedBackVnd": sum("clawed_back"),
    })
}

async fn partner_statement(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let items = scoped(&state, PARTNER_COMMISSIONS, principal.user_id).await?;
    Ok(ok(
        &request_id.0,
        json!({
            "partnerUserId": principal.user_id,
            "totals": commission_totals(&items),
            "items": items.iter().map(entity_view).collect::<Vec<_>>(),
        }),
    ))
}

async fn partner_payouts(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let items = scoped(&state, PARTNER_COMMISSIONS, principal.user_id).await?;
    Ok(ok(
        &request_id.0,
        json!({
            "totals": commission_totals(&items),
            "note": "Lịch chi trả do nền tảng đối soát; chưa nối cổng chi trả tự động.",
        }),
    ))
}

async fn approve_commission(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(commission_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut entity = get_entity(&state, PARTNER_COMMISSIONS, commission_id).await?;
    set(&mut entity.payload, "status", json!("approved"));
    let entity = save_entity(&state, &entity).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn clawback_commission(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(commission_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut entity = get_entity(&state, PARTNER_COMMISSIONS, commission_id).await?;
    if s(&entity.payload, "status") == Some("clawed_back") {
        return Err(ApiError::conflict(
            "ALREADY_CLAWED_BACK",
            "Hoa hồng này đã bị thu hồi trước đó.",
        ));
    }
    set(&mut entity.payload, "status", json!("clawed_back"));
    set(
        &mut entity.payload,
        "clawbackReason",
        json!(s(&body, "reason").unwrap_or("booking_cancelled")),
    );
    set(&mut entity.payload, "clawedBackAt", json!(Utc::now()));
    let entity = save_entity(&state, &entity).await?;
    audit_op(
        &state,
        None,
        principal.user_id,
        "partner_commission.clawback",
        PARTNER_COMMISSIONS,
        entity.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

// ---------------------------------------------------------------------------
// #98 Platform campaigns with co-funding
// ---------------------------------------------------------------------------

async fn create_campaign(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["title"])?;
    let entity = create_entity(
        &state,
        CAMPAIGNS,
        None,
        json!({
            "title": s(&body, "title").unwrap_or_default(),
            "discountPercent": f(&body, "discountPercent"),
            "maxDiscountVnd": i(&body, "maxDiscountVnd"),
            "platformSharePercent": if f(&body, "platformSharePercent") > 0.0 { f(&body, "platformSharePercent") } else { 50.0 },
            "priceAssumed": true,
            "startsAt": body.get("startsAt").cloned().unwrap_or(Value::Null),
            "endsAt": body.get("endsAt").cloned().unwrap_or(Value::Null),
            "usageLimit": body.get("usageLimit").cloned().unwrap_or(Value::Null),
            "usedCount": 0, "status": "active",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_campaigns(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&all(&state, CAMPAIGNS).await?),
    ))
}

async fn campaign_opt_in(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, campaign_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let campaign = get_entity(&state, CAMPAIGNS, campaign_id).await?;
    let entity = create_entity(
        &state,
        CAMPAIGN_OPTINS,
        Some(org_id),
        json!({
            "organizationId": org_id, "campaignId": campaign_id,
            "vendorSharePercent": if f(&body, "vendorSharePercent") > 0.0 {
                f(&body, "vendorSharePercent")
            } else {
                100.0 - f(&campaign.payload, "platformSharePercent")
            },
            "status": "active",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn campaign_redeem(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(campaign_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["organizationId", "amountVnd"])?;
    let org_id = uuid_of(&body, "organizationId").ok_or_else(ApiError::not_found)?;
    let mut campaign = get_entity(&state, CAMPAIGNS, campaign_id).await?;
    if s(&campaign.payload, "status") != Some("active") {
        return Err(ApiError::conflict(
            "CAMPAIGN_INACTIVE",
            "Chiến dịch không còn hoạt động.",
        ));
    }
    let limit = i(&campaign.payload, "usageLimit");
    if limit > 0 && i(&campaign.payload, "usedCount") >= limit {
        return Err(ApiError::conflict(
            "CAMPAIGN_EXHAUSTED",
            "Chiến dịch đã hết lượt sử dụng.",
        ));
    }
    let optin = scoped(&state, CAMPAIGN_OPTINS, org_id)
        .await?
        .into_iter()
        .find(|e| uuid_of(&e.payload, "campaignId") == Some(campaign_id))
        .ok_or_else(|| {
            ApiError::conflict(
                "VENDOR_NOT_OPTED_IN",
                "Nhà cung cấp chưa tham gia chiến dịch này.",
            )
        })?;
    let amount = i(&body, "amountVnd");
    let mut discount = percent_of(amount, f(&campaign.payload, "discountPercent"));
    let cap = i(&campaign.payload, "maxDiscountVnd");
    if cap > 0 {
        discount = discount.min(cap);
    }
    let vendor_share = f(&optin.payload, "vendorSharePercent");
    let vendor_cost = percent_of(discount, vendor_share);
    let platform_cost = discount - vendor_cost;
    let redemption = create_entity(
        &state,
        CAMPAIGN_REDEMPTIONS,
        Some(org_id),
        json!({
            "organizationId": org_id, "campaignId": campaign_id,
            "redeemedByUserId": principal.user_id, "amountVnd": amount,
            "discountVnd": discount, "platformCostVnd": platform_cost,
            "vendorCostVnd": vendor_cost, "status": "redeemed",
        }),
    )
    .await?;
    inc(&mut campaign.payload, "usedCount", 1);
    save_entity(&state, &campaign).await?;
    Ok(created(&request_id.0, entity_view(&redemption)))
}

// ---------------------------------------------------------------------------
// #99/#100 Local rule-based assistant (no external AI provider)
// ---------------------------------------------------------------------------

async fn load_project_for_user(
    state: &AppState,
    project_id: Uuid,
    user_id: Uuid,
) -> ApiResult<PlanningEntity> {
    let project = state
        .store
        .planning_entity("wedding_projects", project_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if uuid_of(&project.payload, "ownerUserId") == Some(user_id) {
        return Ok(project);
    }
    let members = state
        .store
        .planning_entities("project_members", project_id)
        .await?;
    if members
        .iter()
        .any(|m| uuid_of(&m.payload, "userId") == Some(user_id))
    {
        Ok(project)
    } else {
        Err(ApiError::not_found())
    }
}

async fn project_entities(
    state: &AppState,
    kind: &str,
    project_id: Uuid,
) -> ApiResult<Vec<PlanningEntity>> {
    state.store.planning_entities(kind, project_id).await
}

fn fmt_vnd(amount: i64) -> String {
    let raw = amount.abs().to_string();
    let mut out = String::new();
    for (index, ch) in raw.chars().enumerate() {
        if index > 0 && (raw.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if amount < 0 {
        format!("-{out}đ")
    } else {
        format!("{out}đ")
    }
}

async fn ai_assistant(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["message"])?;
    let message = s(&body, "message").unwrap_or_default().to_lowercase();
    let mut basis: Vec<Value> = Vec::new();
    let reply = if let Some(project_id) = uuid_of(&body, "projectId") {
        let project = load_project_for_user(&state, project_id, principal.user_id).await?;
        let checklist = project_entities(&state, "checklist_items", project_id).await?;
        let budget = project_entities(&state, "budget_items", project_id).await?;
        let guests = project_entities(&state, "guest_households", project_id).await?;
        let wedding_date = s(&project.payload, "weddingDate").unwrap_or("chưa chốt");
        let done = checklist
            .iter()
            .filter(|item| s(&item.payload, "status") == Some("done"))
            .count();
        let planned: i64 = budget
            .iter()
            .map(|item| i(&item.payload, "plannedVnd"))
            .sum();
        let quoted: i64 = budget
            .iter()
            .map(|item| i(&item.payload, "quotedVnd"))
            .sum();
        let paid: i64 = budget.iter().map(|item| i(&item.payload, "paidVnd")).sum();
        let guest_count: i64 = guests
            .iter()
            .map(|g| {
                let expected = i(&g.payload, "expectedGuests");
                if expected > 0 {
                    expected
                } else {
                    1 + i(&g.payload, "companions")
                }
            })
            .sum();
        basis.push(json!({"source":"wedding_projects","weddingDate":wedding_date}));
        basis.push(json!({"source":"checklist_items","total":checklist.len(),"done":done}));
        basis.push(
            json!({"source":"budget_items","plannedVnd":planned,"quotedVnd":quoted,"paidVnd":paid}),
        );
        basis.push(json!({"source":"guest_households","households":guests.len(),"expectedGuests":guest_count}));
        if message.contains("ngân sách") || message.contains("budget") || message.contains("tiền")
        {
            format!(
                "Ngân sách dự kiến {} ; đã có báo giá {} ; đã trả {} . Còn lại theo dự kiến {}.",
                fmt_vnd(planned),
                fmt_vnd(quoted),
                fmt_vnd(paid),
                fmt_vnd(planned - paid)
            )
        } else if message.contains("khách") || message.contains("guest") {
            format!(
                "Danh sách hiện có {} hộ, dự kiến khoảng {} khách. Hãy cập nhật RSVP để chốt số bàn với nhà hàng.",
                guests.len(),
                guest_count
            )
        } else if message.contains("việc")
            || message.contains("checklist")
            || message.contains("chuẩn bị")
        {
            let next: Vec<String> = checklist
                .iter()
                .filter(|item| s(&item.payload, "status") != Some("done"))
                .take(3)
                .filter_map(|item| s(&item.payload, "title").map(str::to_owned))
                .collect();
            format!(
                "Checklist đã xong {}/{} việc. Việc tiếp theo: {}.",
                done,
                checklist.len(),
                if next.is_empty() {
                    "không còn việc tồn".to_owned()
                } else {
                    next.join("; ")
                }
            )
        } else if message.contains("ngày") || message.contains("khi nào") {
            format!(
                "Ngày cưới trong hồ sơ: {wedding_date}. Checklist {done}/{} việc đã xong.",
                checklist.len()
            )
        } else {
            format!(
                "Dựa trên hồ sơ của bạn (ngày cưới {wedding_date}): checklist {done}/{} việc, ngân sách dự kiến {}, {} hộ khách. Bạn hỏi cụ thể về ngân sách, khách mời hoặc checklist để tôi trả lời chi tiết từ dữ liệu thật.",
                checklist.len(),
                fmt_vnd(planned),
                guests.len()
            )
        }
    } else {
        basis.push(json!({"source":"none","note":"no projectId supplied"}));
        "Bạn chọn hồ sơ cưới (projectId) để tôi trả lời dựa trên checklist, ngân sách và khách mời thật của bạn. Tôi không bịa giá hay lịch trống của nhà cung cấp.".to_owned()
    };
    Ok(ok(
        &request_id.0,
        json!({
            "reply": reply, "basis": basis, "localHeuristic": true,
            "provider": "local-rule-based",
            "note": "Trợ lý cục bộ theo luật, không gọi AI bên ngoài; số liệu lấy từ hồ sơ thật.",
        }),
    ))
}

/// Extract money amounts from Vietnamese quote text: "15tr", "15 triệu",
/// "1.500.000", "500k". Returns (raw, vnd) pairs in order.
fn parse_amounts(text: &str) -> Vec<Value> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = lower.chars().peekable();
    let flush = |current: &mut String, suffix: &str, out: &mut Vec<Value>| {
        let cleaned: String = current.chars().filter(char::is_ascii_digit).collect();
        if let Ok(value) = cleaned.parse::<i64>() {
            if value > 0 {
                let multiplier = match suffix {
                    "tr" | "triệu" | "trieu" => 1_000_000,
                    "k" | "nghìn" | "nghin" => 1_000,
                    _ => 1,
                };
                // Bare small numbers without suffix are not money.
                if multiplier > 1 || value >= 100_000 {
                    out.push(json!({ "raw": format!("{current}{suffix}"), "amountVnd": value * multiplier }));
                }
            }
        }
        current.clear();
    };
    while let Some(ch) = chars.next() {
        if ch.is_ascii_digit() || (ch == '.' && !current.is_empty()) {
            current.push(ch);
        } else if !current.is_empty() {
            let mut suffix = String::new();
            if ch.is_alphabetic() {
                suffix.push(ch);
                while let Some(next) = chars.peek() {
                    if next.is_alphabetic() && suffix.len() < 5 {
                        suffix.push(*next);
                        chars.next();
                    } else {
                        break;
                    }
                }
            }
            flush(&mut current, suffix.trim(), &mut out);
        }
    }
    if !current.is_empty() {
        flush(&mut current, "", &mut out);
    }
    out
}

async fn ai_suggestion(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_enum(
        &body,
        "kind",
        &["guests", "quote", "seating", "budget"],
        "guests",
    )?;
    let kind = s(&body, "kind").unwrap_or("guests").to_owned();
    let project_id = uuid_of(&body, "projectId");
    if let Some(project_id) = project_id {
        load_project_for_user(&state, project_id, principal.user_id).await?;
    }
    let text = s(&body, "text").unwrap_or_default().to_owned();
    let items: Vec<Value> = match kind.as_str() {
        "guests" => text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| {
                let parts: Vec<&str> = line.split([',', ';', '\t']).map(str::trim).collect();
                let phone = parts
                    .iter()
                    .find(|p| p.chars().filter(char::is_ascii_digit).count() >= 9)
                    .map_or_else(String::new, ToString::to_string);
                let companions = parts
                    .iter()
                    .find_map(|p| p.parse::<i64>().ok())
                    .unwrap_or(0);
                json!({
                    "householdName": parts.first().copied().unwrap_or_default(),
                    "phone": phone, "companions": companions,
                    "expectedGuests": 1 + companions,
                })
            })
            .filter(|item| !s(item, "householdName").unwrap_or_default().is_empty())
            .collect(),
        "quote" => parse_amounts(&text),
        "seating" => {
            let Some(project_id) = project_id else {
                return Err(ApiError::validation(
                    "projectId",
                    "REQUIRED",
                    "Gợi ý xếp bàn cần projectId.",
                ));
            };
            let mut guests = project_entities(&state, "guest_households", project_id).await?;
            guests.sort_by(|a, b| {
                s(&a.payload, "side")
                    .unwrap_or_default()
                    .cmp(s(&b.payload, "side").unwrap_or_default())
            });
            let capacity: i64 = if i(&body, "tableCapacity") > 0 {
                i(&body, "tableCapacity")
            } else {
                10
            };
            let mut tables: Vec<Value> = Vec::new();
            let mut current: Vec<Value> = Vec::new();
            let mut seats: i64 = 0;
            for guest in &guests {
                let size = {
                    let expected = i(&guest.payload, "expectedGuests");
                    if expected > 0 {
                        expected
                    } else {
                        1 + i(&guest.payload, "companions")
                    }
                };
                if seats + size > capacity && !current.is_empty() {
                    tables.push(json!({
                        "tableNumber": tables.len() + 1, "seats": seats,
                        "households": current,
                    }));
                    current = Vec::new();
                    seats = 0;
                }
                seats += size;
                current.push(json!({
                    "householdId": guest.id,
                    "householdName": s(&guest.payload, "householdName").unwrap_or_default(),
                    "guests": size,
                }));
            }
            if !current.is_empty() {
                tables.push(json!({
                    "tableNumber": tables.len() + 1, "seats": seats,
                    "households": current,
                }));
            }
            tables
        }
        _ => {
            // budget: flag categories where quoted exceeds planned.
            let Some(project_id) = project_id else {
                return Err(ApiError::validation(
                    "projectId",
                    "REQUIRED",
                    "Gợi ý ngân sách cần projectId.",
                ));
            };
            project_entities(&state, "budget_items", project_id)
                .await?
                .iter()
                .filter(|item| i(&item.payload, "quotedVnd") > i(&item.payload, "plannedVnd"))
                .map(|item| {
                    json!({
                        "category": s(&item.payload, "category").unwrap_or_default(),
                        "plannedVnd": i(&item.payload, "plannedVnd"),
                        "quotedVnd": i(&item.payload, "quotedVnd"),
                        "overVnd": i(&item.payload, "quotedVnd") - i(&item.payload, "plannedVnd"),
                        "suggestion": "Cân nhắc giảm hạng mục khác hoặc đàm phán lại báo giá; không tự thay đổi ngân sách.",
                    })
                })
                .collect()
        }
    };
    let entity = create_entity(
        &state,
        AI_SUGGESTIONS,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id, "projectId": project_id,
            "kind": kind, "status": "pending", "items": items,
            "localHeuristic": true,
            "note": "Gợi ý cục bộ; chỉ lưu khi người dùng duyệt.",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn approve_suggestion(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(suggestion_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mut entity = get_scoped(&state, AI_SUGGESTIONS, principal.user_id, suggestion_id).await?;
    if s(&entity.payload, "status") != Some("pending") {
        return Err(ApiError::conflict(
            "SUGGESTION_DECIDED",
            "Gợi ý này đã được xử lý trước đó.",
        ));
    }
    let mut applied = json!({ "createdHouseholds": 0 });
    if s(&entity.payload, "kind") == Some("guests") {
        let project_id = uuid_of(&entity.payload, "projectId").ok_or_else(|| {
            ApiError::validation("projectId", "REQUIRED", "Nhập khách cần projectId.")
        })?;
        load_project_for_user(&state, project_id, principal.user_id).await?;
        let mut created_count = 0;
        for item in arr(&entity.payload, "items").to_vec() {
            let now = Utc::now();
            state
                .store
                .put_planning_entity(PlanningEntity {
                    kind: "guest_households".to_owned(),
                    id: Uuid::new_v4(),
                    project_id,
                    payload: json!({
                        "householdName": s(&item, "householdName").unwrap_or_default(),
                        "phone": s(&item, "phone").unwrap_or_default(),
                        "companions": i(&item, "companions"),
                        "expectedGuests": i(&item, "expectedGuests"),
                        "side": "chung", "source": "ai_suggestion_approved",
                    }),
                    created_at: now,
                    updated_at: now,
                })
                .await?;
            created_count += 1;
        }
        applied = json!({ "createdHouseholds": created_count });
    }
    set(&mut entity.payload, "status", json!("approved"));
    set(&mut entity.payload, "applied", applied);
    let entity = save_entity(&state, &entity).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn reject_suggestion(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(suggestion_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mut entity = get_scoped(&state, AI_SUGGESTIONS, principal.user_id, suggestion_id).await?;
    set(&mut entity.payload, "status", json!("rejected"));
    let entity = save_entity(&state, &entity).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

// ---------------------------------------------------------------------------
// #102 Public API keys + signed webhooks
// ---------------------------------------------------------------------------

async fn create_api_key(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let scopes: Vec<Value> = arr(&body, "scopes").to_vec();
    let scopes = if scopes.is_empty() {
        vec![json!("organization:read")]
    } else {
        scopes
    };
    for scope in &scopes {
        if !matches!(
            scope.as_str(),
            Some("organization:read" | "bookings:read" | "leads:read")
        ) {
            return Err(ApiError::validation(
                "scopes",
                "INVALID_VALUE",
                "Phạm vi khóa API không hợp lệ.",
            ));
        }
    }
    let plain = format!("whk_{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let entity = create_entity(
        &state,
        API_KEYS,
        Some(org_id),
        json!({
            "organizationId": org_id, "name": s(&body, "name").unwrap_or("API key"),
            "keyPrefix": &plain[..12], "keyHash": hash_token(&plain),
            "scopes": scopes, "status": "active", "lastUsedAt": Value::Null,
        }),
    )
    .await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "api_key.created",
        API_KEYS,
        entity.id,
    )
    .await;
    let mut view = entity_view(&entity);
    set(&mut view, "apiKey", json!(plain));
    set(
        &mut view,
        "note",
        json!("Khóa chỉ hiển thị một lần; hệ thống chỉ lưu bản băm."),
    );
    Ok(created(&request_id.0, view))
}

async fn list_api_keys(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, API_KEYS, org_id).await?),
    ))
}

async fn revoke_api_key(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, key_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let mut entity = get_scoped(&state, API_KEYS, org_id, key_id).await?;
    set(&mut entity.payload, "status", json!("revoked"));
    let entity = save_entity(&state, &entity).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

fn api_rate_check(key_id: Uuid) -> ApiResult<()> {
    static WINDOWS: Mutex<Option<HashMap<Uuid, (i64, usize)>>> = Mutex::new(None);
    let minute = Utc::now().timestamp() / 60;
    let mut guard = WINDOWS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let map = guard.get_or_insert_with(HashMap::new);
    let entry = map.entry(key_id).or_insert((minute, 0));
    if entry.0 != minute {
        *entry = (minute, 0);
    }
    entry.1 += 1;
    if entry.1 > API_RATE_LIMIT_PER_MINUTE {
        return Err(ApiError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Vượt giới hạn tần suất API, vui lòng thử lại sau.",
        ));
    }
    Ok(())
}

async fn authenticate_api_key(
    state: &AppState,
    headers: &HeaderMap,
    required_scope: &str,
) -> ApiResult<MarketplaceEntity> {
    let plain = headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(ApiError::unauthenticated)?;
    let hash = hash_token(plain.trim());
    let key = all(state, API_KEYS)
        .await?
        .into_iter()
        .find(|e| s(&e.payload, "keyHash") == Some(hash.as_str()))
        .ok_or_else(ApiError::unauthenticated)?;
    if s(&key.payload, "status") != Some("active") {
        return Err(ApiError::unauthenticated());
    }
    if !arr(&key.payload, "scopes")
        .iter()
        .any(|scope| scope.as_str() == Some(required_scope))
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "API_SCOPE_DENIED",
            "Khóa API không có phạm vi cần thiết.",
        ));
    }
    api_rate_check(key.id)?;
    Ok(key)
}

async fn public_api_org(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let key = authenticate_api_key(&state, &headers, "organization:read").await?;
    let org_id = key.scope_id.ok_or_else(ApiError::not_found)?;
    let org = state
        .store
        .organization_by_id(org_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(ok(&request_id.0, json!(org)))
}

async fn public_api_bookings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let key = authenticate_api_key(&state, &headers, "bookings:read").await?;
    let org_id = key.scope_id.ok_or_else(ApiError::not_found)?;
    let items: Vec<Value> = scoped(&state, BOOKINGS, org_id)
        .await?
        .iter()
        .map(|booking| {
            json!({
                "id": booking.id,
                "status": s(&booking.payload, "status").unwrap_or_default(),
                "totalVnd": i(&booking.payload, "totalVnd"),
                "eventDate": booking.payload.get("eventDate").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn openapi_doc(Extension(request_id): Extension<RequestId>) -> ApiResult<Response> {
    let _ = &request_id;
    Ok((
        StatusCode::OK,
        [("content-type", "application/json")],
        json!({
            "openapi": "3.1.0",
            "info": { "title": "Wedding Hub Public API", "version": "1.0.0" },
            "components": { "securitySchemes": { "ApiKeyAuth": {
                "type": "apiKey", "in": "header", "name": "x-api-key" } } },
            "paths": {
                "/api/v1/public-api/v1/organization": { "get": {
                    "summary": "Organization of the API key (scope organization:read)",
                    "security": [{ "ApiKeyAuth": [] }],
                    "responses": { "200": { "description": "OK" } } } },
                "/api/v1/public-api/v1/bookings": { "get": {
                    "summary": "Bookings of the organization (scope bookings:read)",
                    "security": [{ "ApiKeyAuth": [] }],
                    "responses": { "200": { "description": "OK" } } } }
            }
        })
        .to_string(),
    )
        .into_response())
}

/// HMAC-SHA256 hex signature for webhook payloads (`sha256=<hex>` header).
fn hmac_sha256_hex(secret: &str, payload: &str) -> String {
    let mut key = secret.as_bytes().to_vec();
    if key.len() > 64 {
        key = Sha256::digest(&key).to_vec();
    }
    key.resize(64, 0);
    let inner_pad: Vec<u8> = key.iter().map(|byte| byte ^ 0x36).collect();
    let outer_pad: Vec<u8> = key.iter().map(|byte| byte ^ 0x5c).collect();
    let mut inner = Sha256::new();
    inner.update(&inner_pad);
    inner.update(payload.as_bytes());
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(&outer_pad);
    outer.update(inner_hash);
    outer
        .finalize()
        .iter()
        .fold(String::new(), |mut acc, byte| {
            let _ = write!(acc, "{byte:02x}");
            acc
        })
}

async fn create_webhook_endpoint(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    require_fields(&body, &["url"])?;
    let url = s(&body, "url").unwrap_or_default().trim().to_owned();
    if !url.starts_with("https://") && !url.starts_with("http://localhost") {
        return Err(ApiError::validation(
            "url",
            "INVALID_VALUE",
            "Webhook URL phải dùng https (http chỉ cho localhost khi phát triển).",
        ));
    }
    let secret = format!("whsec_{}", Uuid::new_v4().simple());
    let entity = create_entity(
        &state,
        WEBHOOK_ENDPOINTS,
        Some(org_id),
        json!({
            "organizationId": org_id, "url": url,
            "events": if arr(&body, "events").is_empty() { json!(["booking.created"]) } else { json!(arr(&body, "events")) },
            "secret": secret, "status": "active",
        }),
    )
    .await?;
    let mut view = entity_view(&entity);
    set(&mut view, "secret", json!(secret));
    set(
        &mut view,
        "note",
        json!("Secret chỉ hiển thị một lần; chữ ký HMAC-SHA256 ở header x-wedding-hub-signature."),
    );
    Ok(created(&request_id.0, view))
}

async fn list_webhook_endpoints(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, WEBHOOK_ENDPOINTS, org_id).await?),
    ))
}

/// Deliver one webhook payload: HTTPS via rustls with webpki roots,
/// plain HTTP only for localhost development endpoints.
async fn attempt_delivery(
    state: &AppState,
    delivery: &mut MarketplaceEntity,
    endpoint: &MarketplaceEntity,
) -> ApiResult<()> {
    let payload = delivery
        .payload
        .get("payload")
        .map_or_else(|| "{}".to_owned(), Value::to_string);
    let secret = s(&endpoint.payload, "secret").unwrap_or_default();
    let signature = format!("sha256={}", hmac_sha256_hex(secret, &payload));
    set(&mut delivery.payload, "signature", json!(signature));
    inc(&mut delivery.payload, "attempts", 1);
    let url = s(&endpoint.payload, "url").unwrap_or_default().to_owned();
    let result = deliver_http(&url, &payload, &signature).await;
    match result {
        Ok(status) if (200..300).contains(&status) => {
            set(&mut delivery.payload, "status", json!("delivered"));
            set(&mut delivery.payload, "responseStatus", json!(status));
            set(&mut delivery.payload, "deliveredAt", json!(Utc::now()));
        }
        Ok(status) => {
            set(&mut delivery.payload, "responseStatus", json!(status));
            mark_delivery_retry(delivery, &format!("HTTP {status}"));
        }
        Err(reason) => mark_delivery_retry(delivery, &reason),
    }
    save_entity(state, delivery).await?;
    Ok(())
}

fn mark_delivery_retry(delivery: &mut MarketplaceEntity, reason: &str) {
    let attempts = i(&delivery.payload, "attempts");
    set(&mut delivery.payload, "lastError", json!(reason));
    if attempts >= 5 {
        set(&mut delivery.payload, "status", json!("failed"));
    } else {
        set(&mut delivery.payload, "status", json!("retrying"));
        let backoff_seconds = 60_i64 * 2_i64.pow(u32::try_from(attempts).unwrap_or(0));
        set(
            &mut delivery.payload,
            "nextAttemptAt",
            json!(Utc::now() + Duration::seconds(backoff_seconds)),
        );
    }
}

async fn deliver_http(url: &str, payload: &str, signature: &str) -> Result<u16, String> {
    if let Some(rest) = url.strip_prefix("https://") {
        return deliver_https(rest, payload, signature).await;
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return Err("Webhook URL không hợp lệ".to_owned());
    };
    let (host_port, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, "/"),
    };
    let mut stream = tokio::time::timeout(
        Duration::seconds(5)
            .to_std()
            .unwrap_or(std::time::Duration::from_secs(5)),
        tokio::net::TcpStream::connect(host_port),
    )
    .await
    .map_err(|_| "webhook connect timeout".to_owned())?
    .map_err(|error| format!("webhook connect failed: {error}"))?;
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: {host_port}\r\ncontent-type: application/json\r\nx-wedding-hub-signature: {signature}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|error| format!("webhook write failed: {error}"))?;
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response).await;
    response
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "webhook response unreadable".to_owned())
}

/// HTTPS delivery with certificate verification against webpki roots.
async fn deliver_https(rest: &str, payload: &str, signature: &str) -> Result<u16, String> {
    let (host_port, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, "/"),
    };
    let host = host_port.split(':').next().unwrap_or(host_port);
    let connect_target = if host_port.contains(':') {
        host_port.to_owned()
    } else {
        format!("{host_port}:443")
    };
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = std::sync::Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|error| format!("webhook TLS config failed: {error}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(std::sync::Arc::new(config));
    let server_name = rustls::pki_types::ServerName::try_from(host.to_owned())
        .map_err(|_| "webhook host không hợp lệ".to_owned())?;
    let timeout = std::time::Duration::from_secs(5);
    let tcp = tokio::time::timeout(timeout, tokio::net::TcpStream::connect(&connect_target))
        .await
        .map_err(|_| "webhook connect timeout".to_owned())?
        .map_err(|error| format!("webhook connect failed: {error}"))?;
    let mut stream = tokio::time::timeout(timeout, connector.connect(server_name, tcp))
        .await
        .map_err(|_| "webhook TLS timeout".to_owned())?
        .map_err(|error| format!("webhook TLS failed: {error}"))?;
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: {host}\r\ncontent-type: application/json\r\nx-wedding-hub-signature: {signature}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|error| format!("webhook write failed: {error}"))?;
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response).await;
    response
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "webhook response unreadable".to_owned())
}

async fn test_webhook_endpoint(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, endpoint_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let endpoint = get_scoped(&state, WEBHOOK_ENDPOINTS, org_id, endpoint_id).await?;
    let event = s(&body, "event").unwrap_or("webhook.test").to_owned();
    let mut delivery = create_entity(
        &state,
        WEBHOOK_DELIVERIES,
        Some(org_id),
        json!({
            "organizationId": org_id, "endpointId": endpoint_id, "event": event,
            "payload": { "event": event, "organizationId": org_id, "sentAt": Utc::now() },
            "status": "queued", "attempts": 0,
        }),
    )
    .await?;
    attempt_delivery(&state, &mut delivery, &endpoint).await?;
    let delivery = get_entity(&state, WEBHOOK_DELIVERIES, delivery.id).await?;
    Ok(created(&request_id.0, entity_view(&delivery)))
}

async fn list_webhook_deliveries(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, WEBHOOK_DELIVERIES, org_id).await?),
    ))
}

async fn retry_webhook_delivery(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, delivery_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut delivery = get_scoped(&state, WEBHOOK_DELIVERIES, org_id, delivery_id).await?;
    let endpoint_id = uuid_of(&delivery.payload, "endpointId").ok_or_else(ApiError::not_found)?;
    let endpoint = get_scoped(&state, WEBHOOK_ENDPOINTS, org_id, endpoint_id).await?;
    attempt_delivery(&state, &mut delivery, &endpoint).await?;
    let delivery = get_entity(&state, WEBHOOK_DELIVERIES, delivery_id).await?;
    Ok(ok(&request_id.0, entity_view(&delivery)))
}

/// Background retry worker for due webhook deliveries.
pub fn spawn_webhook_worker(state: AppState) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            ticker.tick().await;
            let Ok(deliveries) = all(&state, WEBHOOK_DELIVERIES).await else {
                continue;
            };
            for mut delivery in deliveries {
                let due = s(&delivery.payload, "status") == Some("retrying")
                    && parse_datetime(s(&delivery.payload, "nextAttemptAt"))
                        .is_none_or(|at| at <= Utc::now());
                if !due {
                    continue;
                }
                let Some(endpoint_id) = uuid_of(&delivery.payload, "endpointId") else {
                    continue;
                };
                if let Ok(endpoint) = get_entity(&state, WEBHOOK_ENDPOINTS, endpoint_id).await {
                    let _ = attempt_delivery(&state, &mut delivery, &endpoint).await;
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// #103 Integration adapters (Zalo OA / calendar / accounting)
// ---------------------------------------------------------------------------

async fn connect_integration(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, provider)): Path<(Uuid, String)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    if !matches!(
        provider.as_str(),
        "zalo_oa" | "google_calendar" | "apple_calendar" | "accounting"
    ) {
        return Err(ApiError::validation(
            "provider",
            "INVALID_VALUE",
            "Nhà cung cấp tích hợp không được hỗ trợ.",
        ));
    }
    // Credentials are never echoed back: the secret lives under
    // `config` (stripped from every view, see entity_view) and only a
    // masked hint is visible. Live sync stays configured_unverified
    // until a real provider call succeeds (#103 Zalo send job flips
    // its own `verified` flag on success).
    let credential = s(&body, "credential").unwrap_or_default();
    let entity = create_entity(
        &state,
        INTEGRATIONS,
        Some(org_id),
        json!({
            "organizationId": org_id, "provider": provider,
            "status": if credential.is_empty() { "not_configured" } else { "configured_unverified" },
            "credentialHint": if credential.len() > 4 { format!("…{}", &credential[credential.len() - 4..]) } else { String::new() },
            "syncDirection": s(&body, "syncDirection").unwrap_or("two_way"),
            "conflictPolicy": s(&body, "conflictPolicy").unwrap_or("platform_wins"),
            "verified": false,
            "config": {
                "credential": credential,
                "oaId": s(&body, "oaId").unwrap_or_default(),
            },
            "note": "Adapter + cấu hình; đồng bộ thật chưa kiểm chứng vì chưa có thông tin xác thực của nhà cung cấp.", 
        }),
    )
    .await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "integration.connected",
        INTEGRATIONS,
        entity.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_integrations(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, INTEGRATIONS, org_id).await?),
    ))
}

async fn calendar_ics(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    // Hardened feed (#103): DTSTAMP/DTEND, escaped + folded text,
    // all-day aware, dateless bookings skipped. See platform_ext.
    let bookings = scoped(&state, BOOKINGS, org_id).await?;
    let ics = crate::platform_ext::build_ical(&bookings, Utc::now());
    Ok((
        StatusCode::OK,
        [("content-type", "text/calendar; charset=utf-8")],
        ics,
    )
        .into_response())
}

async fn accounting_csv(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut csv = String::from("receivable_id,booking_id,amount_vnd,status,due_at\n");
    for receivable in scoped(&state, RECEIVABLES, org_id).await? {
        let _ = writeln!(
            csv,
            "{},{},{},{},{}",
            receivable.id,
            s(&receivable.payload, "bookingId").unwrap_or_default(),
            i(&receivable.payload, "amountVnd"),
            s(&receivable.payload, "status").unwrap_or_default(),
            s(&receivable.payload, "dueAt").unwrap_or_default()
        );
    }
    Ok((
        StatusCode::OK,
        [("content-type", "text/csv; charset=utf-8")],
        csv,
    )
        .into_response())
}

// ---------------------------------------------------------------------------
// #104 Market analytics (anonymized aggregates only)
// ---------------------------------------------------------------------------

fn median(values: &mut [i64]) -> i64 {
    if values.is_empty() {
        return 0;
    }
    values.sort_unstable();
    values[values.len() / 2]
}

async fn analytics_payload(state: &AppState) -> ApiResult<Value> {
    let bookings = all(state, BOOKINGS).await?;
    let mut by_category: HashMap<String, Vec<i64>> = HashMap::new();
    let mut by_month: HashMap<String, usize> = HashMap::new();
    for booking in &bookings {
        let category = s(&booking.payload, "categoryCode")
            .unwrap_or("unknown")
            .to_owned();
        by_category
            .entry(category)
            .or_default()
            .push(i(&booking.payload, "totalVnd"));
        let month = s(&booking.payload, "eventDate")
            .unwrap_or_default()
            .get(..7)
            .unwrap_or("unknown")
            .to_owned();
        *by_month.entry(month).or_default() += 1;
    }
    let categories: Vec<Value> = by_category
        .into_iter()
        .map(|(category, mut totals)| {
            let count = totals.len();
            if count < ANALYTICS_MIN_GROUP {
                json!({ "categoryCode": category, "bookings": count, "suppressed": true,
                        "note": "Nhóm quá nhỏ, ẩn để bảo vệ ẩn danh." })
            } else {
                json!({ "categoryCode": category, "bookings": count,
                        "medianTotalVnd": median(&mut totals), "suppressed": false })
            }
        })
        .collect();
    let resources = all(state, RESOURCES).await?.len();
    let reservations = all(state, RESERVATIONS).await?.len();
    Ok(json!({
        "categories": categories,
        "demandByMonth": by_month,
        "availabilityForecast": {
            "resources": resources, "activeReservations": reservations,
            "note": "Dự báo từ lịch giữ chỗ thật; không phải cam kết còn lịch.",
        },
        "anonymized": true, "minGroupSize": ANALYTICS_MIN_GROUP,
    }))
}

async fn market_analytics(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    Ok(ok(&request_id.0, analytics_payload(&state).await?))
}

async fn market_insights(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(&request_id.0, analytics_payload(&state).await?))
}

// ---------------------------------------------------------------------------
// #105 Post-wedding care
// ---------------------------------------------------------------------------

async fn post_wedding_thank_you(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let project = load_project_for_user(&state, project_id, principal.user_id).await?;
    let guests = project_entities(&state, "guest_households", project_id).await?;
    let gift_records = project_entities(&state, "gift_records", project_id).await?;
    let template = s(&body, "messageTemplate")
        .unwrap_or("Cảm ơn {{householdName}} đã đến chung vui cùng chúng tôi!");
    let drafts: Vec<Value> = guests
        .iter()
        .map(|guest| {
            json!({
                "householdId": guest.id,
                "householdName": s(&guest.payload, "householdName").unwrap_or_default(),
                "message": template.replace(
                    "{{householdName}}",
                    s(&guest.payload, "householdName").unwrap_or_default(),
                ),
                "hasGiftRecord": gift_records.iter().any(|gift| {
                    uuid_of(&gift.payload, "householdId") == Some(guest.id)
                }),
            })
        })
        .collect();
    let wedding_date = parse_datetime(s(&project.payload, "weddingDate"));
    let entity = create_entity(
        &state,
        POST_WEDDING,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id, "projectId": project_id,
            "kind": "thank_you", "status": "drafted", "drafts": drafts,
            "anniversaryAt": wedding_date.map(|date| date + Duration::days(365)),
            "referralInvite": format!("/dang-ky?ref={}", random_code("WH")),
            "note": "Bản nháp lời cảm ơn; cặp đôi duyệt rồi gửi qua Zalo/thiệp, hệ thống không tự gửi cho khách không có tài khoản.",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn my_post_wedding(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, POST_WEDDING, principal.user_id).await?),
    ))
}

// ---------------------------------------------------------------------------
// #106 Concierge / planner support queue
// ---------------------------------------------------------------------------

async fn create_concierge(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["topic"])?;
    if let Some(project_id) = uuid_of(&body, "projectId") {
        load_project_for_user(&state, project_id, principal.user_id).await?;
    }
    let entity = create_entity(
        &state,
        CONCIERGE,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id,
            "projectId": body.get("projectId").cloned().unwrap_or(Value::Null),
            "topic": s(&body, "topic").unwrap_or_default(),
            "detail": s(&body, "detail").unwrap_or_default(),
            "quoteId": body.get("quoteId").cloned().unwrap_or(Value::Null),
            "status": "queued", "assigneeUserId": Value::Null,
            "slaDueAt": Utc::now() + Duration::hours(24),
            "review": Value::Null,
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn my_concierge(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, CONCIERGE, principal.user_id).await?),
    ))
}

async fn admin_concierge(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    Ok(ok(
        &request_id.0,
        items_view(&all(&state, CONCIERGE).await?),
    ))
}

async fn assign_concierge(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(request_id_entity): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut entity = get_entity(&state, CONCIERGE, request_id_entity).await?;
    set(
        &mut entity.payload,
        "assigneeUserId",
        json!(uuid_of(&body, "assigneeUserId").unwrap_or(principal.user_id)),
    );
    set(&mut entity.payload, "status", json!("assigned"));
    let entity = save_entity(&state, &entity).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn review_concierge(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(request_id_entity): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["notes"])?;
    let mut entity = get_entity(&state, CONCIERGE, request_id_entity).await?;
    set(
        &mut entity.payload,
        "review",
        json!({
            "notes": s(&body, "notes").unwrap_or_default(),
            "checklist": body.get("checklist").cloned().unwrap_or(json!([])),
            "reviewedBy": principal.user_id, "reviewedAt": Utc::now(),
        }),
    );
    set(&mut entity.payload, "status", json!("reviewed"));
    let entity = save_entity(&state, &entity).await?;
    if let Some(user_id) = entity.scope_id {
        let _ = notifications::notify(
            &state,
            user_id,
            None,
            "message_received",
            &[("senderName", "Concierge Wedding Hub")],
        )
        .await;
    }
    Ok(ok(&request_id.0, entity_view(&entity)))
}

// ---------------------------------------------------------------------------
// #107 i18n dictionary (invitation / wedding website first)
// ---------------------------------------------------------------------------

async fn i18n_dictionary(
    State(_state): State<AppState>,
    Path(locale): Path<String>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let messages = match locale.as_str() {
        "en" => json!({
            "invitationTitle": "Wedding Invitation", "countdown": "Counting down",
            "schedule": "Schedule", "venue": "Venue", "directions": "Get directions",
            "rsvp": "RSVP", "attending": "Joyfully accepts", "declining": "Regretfully declines",
            "guests": "Number of guests", "wishes": "Send wishes",
            "giftQr": "Wedding gift QR (optional)", "dressCode": "Dress code",
            "ourStory": "Our story", "album": "Album", "faq": "FAQ",
            "saveTheDate": "Save the date", "thankYou": "Thank you",
        }),
        "vi" => json!({
            "invitationTitle": "Thiệp cưới", "countdown": "Đếm ngược",
            "schedule": "Lịch trình", "venue": "Địa điểm", "directions": "Chỉ đường",
            "rsvp": "Xác nhận tham dự", "attending": "Sẽ tham dự", "declining": "Không tham dự được",
            "guests": "Số khách đi cùng", "wishes": "Gửi lời chúc",
            "giftQr": "QR mừng cưới (tùy chọn)", "dressCode": "Trang phục",
            "ourStory": "Câu chuyện của chúng tôi", "album": "Album ảnh", "faq": "Câu hỏi thường gặp",
            "saveTheDate": "Lưu ngày cưới", "thankYou": "Cảm ơn bạn",
        }),
        _ => return Err(ApiError::not_found()),
    };
    Ok(ok(
        &request_id.0,
        json!({ "locale": locale, "messages": messages }),
    ))
}

// ---------------------------------------------------------------------------
// #108 Custom-domain storefront config
// ---------------------------------------------------------------------------

async fn put_storefront(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let raw_domain = s(&body, "customDomain").unwrap_or_default().trim();
    let domain = if raw_domain.is_empty() {
        String::new()
    } else {
        crate::platform_ext::normalize_domain(raw_domain)
            .map_err(|reason| ApiError::validation("customDomain", "INVALID_VALUE", &reason))?
    };
    let existing = scoped(&state, STOREFRONTS, org_id)
        .await?
        .into_iter()
        .next();
    let token = existing
        .as_ref()
        .and_then(|e| s(&e.payload, "verificationToken").map(str::to_owned))
        .unwrap_or_else(|| format!("wedding-hub-verify={}", Uuid::new_v4().simple()));
    let payload = json!({
        "organizationId": org_id, "customDomain": domain,
        "brandColor": s(&body, "brandColor").unwrap_or("#9f1239"),
        "logoUrl": s(&body, "logoUrl").unwrap_or_default(),
        "verificationToken": token,
        "dnsStatus": "pending", "tlsStatus": "not_provisioned",
        "note": "Cấu hình storefront; vòng đời tên miền (pending_dns -> verified -> tls_pending -> active) quản lý qua /custom-domains (#108).",
    });
    let entity = match existing {
        Some(mut entity) => {
            entity.payload = payload;
            save_entity(&state, &entity).await?
        }
        None => create_entity(&state, STOREFRONTS, Some(org_id), payload).await?,
    };
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn get_storefront(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let entity = scoped(&state, STOREFRONTS, org_id)
        .await?
        .into_iter()
        .next()
        .ok_or_else(ApiError::not_found)?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn resolve_storefront(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    let host = query_str(&query, "host").unwrap_or_default().to_lowercase();
    let entity = all(&state, STOREFRONTS)
        .await?
        .into_iter()
        .find(|e| s(&e.payload, "customDomain") == Some(host.as_str()))
        .ok_or_else(ApiError::not_found)?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

// ---------------------------------------------------------------------------
// #109 Loyalty points
// ---------------------------------------------------------------------------

fn loyalty_tier(lifetime_points: i64) -> &'static str {
    match lifetime_points {
        points if points >= 500 => "platinum",
        points if points >= 200 => "gold",
        points if points >= 50 => "silver",
        _ => "member",
    }
}

async fn loyalty_account(state: &AppState, user_id: Uuid) -> ApiResult<MarketplaceEntity> {
    if let Some(entity) = scoped(state, LOYALTY_ACCOUNTS, user_id)
        .await?
        .into_iter()
        .next()
    {
        return Ok(entity);
    }
    create_entity(
        state,
        LOYALTY_ACCOUNTS,
        Some(user_id),
        json!({ "userId": user_id, "points": 0, "lifetimePoints": 0, "tier": "member" }),
    )
    .await
}

async fn my_loyalty(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let account = loyalty_account(&state, principal.user_id).await?;
    let entries = scoped(&state, LOYALTY_ENTRIES, principal.user_id).await?;
    let expiring: i64 = entries
        .iter()
        .filter(|entry| {
            i(&entry.payload, "points") > 0
                && parse_datetime(s(&entry.payload, "expiresAt"))
                    .is_some_and(|end| end < Utc::now() + Duration::days(30))
        })
        .map(|entry| i(&entry.payload, "points"))
        .sum();
    let mut view = entity_view(&account);
    set(&mut view, "expiringWithin30Days", json!(expiring));
    set(
        &mut view,
        "entries",
        json!(entries.iter().map(entity_view).collect::<Vec<_>>()),
    );
    Ok(ok(&request_id.0, view))
}

async fn accrue_loyalty(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["bookingId"])?;
    let booking_id = uuid_of(&body, "bookingId").ok_or_else(ApiError::not_found)?;
    let booking = get_entity(&state, BOOKINGS, booking_id).await?;
    if !matches!(
        s(&booking.payload, "status"),
        Some("completed" | "confirmed")
    ) {
        return Err(ApiError::conflict(
            "BOOKING_NOT_COMPLETED",
            "Chỉ tích điểm cho booking đã xác nhận/hoàn thành.",
        ));
    }
    let user_id = uuid_of(&booking.payload, "coupleUserId").ok_or_else(ApiError::not_found)?;
    if all(&state, LOYALTY_ENTRIES)
        .await?
        .iter()
        .any(|e| uuid_of(&e.payload, "bookingId") == Some(booking_id))
    {
        return Err(ApiError::conflict(
            "POINTS_ALREADY_ACCRUED",
            "Booking này đã được tích điểm.",
        ));
    }
    let points = i(&booking.payload, "totalVnd") / LOYALTY_VND_PER_POINT;
    let entry = create_entity(
        &state,
        LOYALTY_ENTRIES,
        Some(user_id),
        json!({
            "userId": user_id, "bookingId": booking_id, "points": points,
            "kind": "earn", "expiresAt": Utc::now() + Duration::days(365),
        }),
    )
    .await?;
    let mut account = loyalty_account(&state, user_id).await?;
    let lifetime = i(&account.payload, "lifetimePoints") + points;
    inc(&mut account.payload, "points", points);
    set(&mut account.payload, "lifetimePoints", json!(lifetime));
    set(&mut account.payload, "tier", json!(loyalty_tier(lifetime)));
    save_entity(&state, &account).await?;
    Ok(created(&request_id.0, entity_view(&entry)))
}

async fn redeem_loyalty(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let points = i(&body, "points");
    if points <= 0 {
        return Err(ApiError::validation(
            "points",
            "INVALID_VALUE",
            "Số điểm đổi phải lớn hơn 0.",
        ));
    }
    let mut account = loyalty_account(&state, principal.user_id).await?;
    if i(&account.payload, "points") < points {
        return Err(ApiError::conflict(
            "INSUFFICIENT_POINTS",
            "Số điểm hiện có không đủ để đổi.",
        ));
    }
    let value_vnd = points * LOYALTY_POINT_VALUE_VND;
    let code = random_code("DIEM");
    create_entity(
        &state,
        COUPONS,
        None,
        json!({
            "code": code, "title": "Voucher đổi điểm thưởng",
            "kind": "loyalty", "discountType": "fixed",
            "discountValue": value_vnd, "maxDiscountVnd": value_vnd,
            "minAmountVnd": 0, "usageLimit": 1, "perUserLimit": 1,
            "usedCount": 0, "costBearer": "platform", "active": true,
            "ownerUserId": principal.user_id,
        }),
    )
    .await?;
    create_entity(
        &state,
        LOYALTY_ENTRIES,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id, "points": -points, "kind": "redeem",
            "voucherCode": code, "valueVnd": value_vnd,
        }),
    )
    .await?;
    inc(&mut account.payload, "points", -(points));
    let account = save_entity(&state, &account).await?;
    Ok(created(
        &request_id.0,
        json!({
            "voucherCode": code, "valueVnd": value_vnd,
            "remainingPoints": i(&account.payload, "points"),
        }),
    ))
}

// ---------------------------------------------------------------------------
// #110/#111 Partner offers (insurance / honeymoon / lodging / gifts)
// ---------------------------------------------------------------------------

async fn create_partner_offer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["title"])?;
    require_enum(
        &body,
        "kind",
        &["insurance", "honeymoon", "lodging", "gift"],
        "honeymoon",
    )?;
    let kind = s(&body, "kind").unwrap_or("honeymoon").to_owned();
    let entity = create_entity(
        &state,
        PARTNER_OFFERS,
        None,
        json!({
            "kind": kind, "title": s(&body, "title").unwrap_or_default(),
            "partnerName": s(&body, "partnerName").unwrap_or_default(),
            "description": s(&body, "description").unwrap_or_default(),
            "externalUrl": s(&body, "externalUrl").unwrap_or_default(),
            "licensedPartner": b(&body, "licensedPartner"),
            "affiliate": true, "label": "Đối tác liên kết",
            "disclaimer": if kind == "insurance" {
                "Bảo hiểm chỉ do đối tác được cấp phép cung cấp; Wedding Hub chỉ giới thiệu, không bán bảo hiểm."
            } else {
                "Dịch vụ do đối tác liên kết cung cấp ngoài lõi vận hành ngày cưới."
            },
            "status": "active", "clicks": 0, "leads": 0,
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_partner_offers(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    let kind = query_str(&query, "kind").map(str::to_owned);
    let items: Vec<Value> = all(&state, PARTNER_OFFERS)
        .await?
        .iter()
        .filter(|e| s(&e.payload, "status") == Some("active"))
        .filter(|e| {
            kind.as_deref()
                .is_none_or(|k| s(&e.payload, "kind") == Some(k))
        })
        .map(entity_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn partner_offer_lead(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(offer_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut offer = get_entity(&state, PARTNER_OFFERS, offer_id).await?;
    if s(&offer.payload, "kind") == Some("insurance") && !b(&offer.payload, "licensedPartner") {
        return Err(ApiError::conflict(
            "PARTNER_NOT_LICENSED",
            "Đối tác bảo hiểm chưa được xác minh giấy phép, chưa thể giới thiệu.",
        ));
    }
    let lead = create_entity(
        &state,
        PARTNER_OFFER_LEADS,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id, "offerId": offer_id,
            "kind": s(&offer.payload, "kind").unwrap_or_default(),
            "note": s(&body, "note").unwrap_or_default(), "status": "sent_to_partner",
        }),
    )
    .await?;
    inc(&mut offer.payload, "leads", 1);
    save_entity(&state, &offer).await?;
    Ok(created(&request_id.0, entity_view(&lead)))
}

// ---------------------------------------------------------------------------
// #112 Advanced platform admin
// ---------------------------------------------------------------------------

async fn executive_report(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let bookings = all(&state, BOOKINGS).await?;
    let gmv: i64 = bookings.iter().map(|b| i(&b.payload, "totalVnd")).sum();
    let subscriptions = all(&state, SUBSCRIPTIONS).await?;
    let mut by_plan: HashMap<String, usize> = HashMap::new();
    for sub in &subscriptions {
        *by_plan
            .entry(s(&sub.payload, "planCode").unwrap_or("unknown").to_owned())
            .or_default() += 1;
    }
    let commissions = all(&state, PARTNER_COMMISSIONS).await?;
    let sponsored = all(&state, SPONSORED).await?;
    Ok(ok(
        &request_id.0,
        json!({
            "bookings": bookings.len(), "gmvVnd": gmv,
            "subscriptionsByPlan": by_plan,
            "partnerCommissions": commission_totals(&commissions),
            "sponsored": {
                "placements": sponsored.len(),
                "impressions": sponsored.iter().map(|e| i(&e.payload, "impressions")).sum::<i64>(),
                "clicks": sponsored.iter().map(|e| i(&e.payload, "clicks")).sum::<i64>(),
                "spentVnd": sponsored.iter().map(|e| i(&e.payload, "spentVnd")).sum::<i64>(),
            },
            "generatedAt": Utc::now(),
        }),
    ))
}

async fn admin_overview(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let fraud_open = all(&state, FRAUD_SIGNALS)
        .await?
        .iter()
        .filter(|e| s(&e.payload, "status") == Some("open"))
        .count();
    let concierge_queued = all(&state, CONCIERGE)
        .await?
        .iter()
        .filter(|e| s(&e.payload, "status") == Some("queued"))
        .count();
    Ok(ok(
        &request_id.0,
        json!({
            "bookings": all(&state, BOOKINGS).await?.len(),
            "subscriptions": all(&state, SUBSCRIPTIONS).await?.len(),
            "openFraudSignals": fraud_open,
            "queuedConcierge": concierge_queued,
            "pendingDeletionRequests": all(&state, DELETION_REQUESTS).await?
                .iter().filter(|e| s(&e.payload, "status") == Some("pending")).count(),
        }),
    ))
}

/// Compute fraud signals from real data and persist new ones (deduped by
/// fingerprint): duplicate leads by phone, coupon redemption velocity,
/// review bursts by one user, referral claim velocity.
async fn refresh_fraud_signals(state: &AppState) -> ApiResult<Vec<MarketplaceEntity>> {
    let existing: Vec<String> = all(state, FRAUD_SIGNALS)
        .await?
        .iter()
        .filter_map(|e| s(&e.payload, "fingerprint").map(str::to_owned))
        .collect();
    let mut candidates: Vec<(String, String, Value)> = Vec::new();
    // Duplicate leads: same phone on 3+ leads.
    let mut lead_phones: HashMap<String, usize> = HashMap::new();
    for lead in all(state, VENDOR_LEADS).await? {
        if let Some(phone) = s(&lead.payload, "phone").filter(|p| !p.is_empty()) {
            *lead_phones.entry(phone.to_owned()).or_default() += 1;
        }
    }
    for (phone, count) in lead_phones {
        if count >= 3 {
            candidates.push((
                format!("duplicate_lead:{phone}"),
                "duplicate_lead".to_owned(),
                json!({ "phone": phone, "leadCount": count }),
            ));
        }
    }
    // Coupon velocity: same user redeeming 3+ times.
    let mut redeemers: HashMap<String, usize> = HashMap::new();
    for redemption in all(state, COUPON_REDEMPTIONS).await? {
        if let Some(user) = s(&redemption.payload, "userId") {
            *redeemers.entry(user.to_owned()).or_default() += 1;
        }
    }
    for (user, count) in redeemers {
        if count >= 3 {
            candidates.push((
                format!("coupon_velocity:{user}"),
                "coupon_velocity".to_owned(),
                json!({ "userId": user, "redemptions": count }),
            ));
        }
    }
    // Review burst: one couple reviewing 3+ vendors.
    let mut reviewers: HashMap<String, usize> = HashMap::new();
    for review in all(state, REVIEWS).await? {
        if let Some(user) =
            s(&review.payload, "coupleUserId").or_else(|| s(&review.payload, "authorUserId"))
        {
            *reviewers.entry(user.to_owned()).or_default() += 1;
        }
    }
    for (user, count) in reviewers {
        if count >= 3 {
            candidates.push((
                format!("review_burst:{user}"),
                "review_burst".to_owned(),
                json!({ "userId": user, "reviews": count }),
            ));
        }
    }
    for (fingerprint, kind, detail) in candidates {
        if !existing.contains(&fingerprint) {
            create_entity(
                state,
                FRAUD_SIGNALS,
                None,
                json!({
                    "fingerprint": fingerprint, "kind": kind, "detail": detail,
                    "status": "open", "severity": "medium",
                }),
            )
            .await?;
        }
    }
    all(state, FRAUD_SIGNALS).await
}

async fn list_fraud_signals(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    Ok(ok(
        &request_id.0,
        items_view(&refresh_fraud_signals(&state).await?),
    ))
}

async fn decide_fraud_signal(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(signal_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_enum(
        &body,
        "decision",
        &["dismiss", "dismissed", "confirm", "confirmed", "escalate"],
        "dismiss",
    )?;
    let mut entity = get_entity(&state, FRAUD_SIGNALS, signal_id).await?;
    let status = match s(&body, "decision").unwrap_or("dismiss") {
        "confirm" | "confirmed" => "confirmed",
        "escalate" => "escalated",
        _ => "dismissed",
    };
    set(&mut entity.payload, "status", json!(status));
    set(&mut entity.payload, "decidedBy", json!(principal.user_id));
    set(&mut entity.payload, "decidedAt", json!(Utc::now()));
    let entity = save_entity(&state, &entity).await?;
    audit_op(
        &state,
        None,
        principal.user_id,
        "fraud_signal.decided",
        FRAUD_SIGNALS,
        entity.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn feature_flags_entity(state: &AppState) -> ApiResult<MarketplaceEntity> {
    if let Some(entity) = all(state, FEATURE_FLAGS).await?.into_iter().next() {
        return Ok(entity);
    }
    create_entity(
        state,
        FEATURE_FLAGS,
        None,
        json!({ "flags": {
            "sponsoredPlacements": true, "partnerReferrals": true,
            "localAssistant": true, "publicApi": true, "loyalty": true,
        } }),
    )
    .await
}

async fn get_feature_flags(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let entity = feature_flags_entity(&state).await?;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn put_feature_flags(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut entity = feature_flags_entity(&state).await?;
    let mut flags = entity
        .payload
        .get("flags")
        .cloned()
        .unwrap_or_else(|| json!({}));
    if let (Some(target), Some(patch)) = (
        flags.as_object_mut(),
        body.get("flags").and_then(Value::as_object),
    ) {
        for (key, value) in patch {
            target.insert(key.clone(), value.clone());
        }
    }
    // Single-flag form used by the admin UI: { key, enabled }.
    if let (Some(key), Some(enabled)) = (s(&body, "key"), body.get("enabled")) {
        if let Some(target) = flags.as_object_mut() {
            target.insert(key.to_owned(), enabled.clone());
        }
    }
    set(&mut entity.payload, "flags", flags);
    let entity = save_entity(&state, &entity).await?;
    audit_op(
        &state,
        None,
        principal.user_id,
        "feature_flags.updated",
        FEATURE_FLAGS,
        entity.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn admin_audit_logs(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let search = query_str(&query, "query")
        .unwrap_or_default()
        .to_lowercase();
    let org_id = query_str(&query, "organizationId").and_then(|raw| Uuid::parse_str(raw).ok());
    let entries = match org_id {
        Some(org_id) => state.store.audit_entries_of_org(org_id, 200).await?,
        None => Vec::new(),
    };
    let items: Vec<Value> = entries
        .into_iter()
        .filter(|entry| {
            search.is_empty()
                || entry.action.to_lowercase().contains(&search)
                || entry.resource_type.to_lowercase().contains(&search)
        })
        .map(|entry| json!(entry))
        .collect();
    Ok(ok(
        &request_id.0,
        json!({
            "items": items,
            "note": "Lọc theo organizationId; audit toàn nền tảng cần chỉ mục riêng khi quy mô lớn.",
        }),
    ))
}

// ---------------------------------------------------------------------------
// Data export / account deletion / push registry
// ---------------------------------------------------------------------------

async fn data_export(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let user = state
        .store
        .user_by_id(principal.user_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let projects: Vec<Value> = state
        .store
        .planning_entities_all("wedding_projects")
        .await?
        .iter()
        .filter(|p| uuid_of(&p.payload, "ownerUserId") == Some(principal.user_id))
        .map(|p| {
            let mut view = p.payload.clone();
            set(&mut view, "id", json!(p.id));
            view
        })
        .collect();
    audit_op(
        &state,
        None,
        principal.user_id,
        "data.exported",
        "users",
        principal.user_id,
    )
    .await;
    Ok(ok(
        &request_id.0,
        json!({
            "exportedAt": Utc::now(),
            "user": {
                "id": user.id, "email": user.email, "phone": user.phone,
                "displayName": user.display_name, "createdAt": user.created_at,
            },
            "memberships": principal.memberships.iter()
                .map(|(org, role)| json!({ "organizationId": org, "role": role }))
                .collect::<Vec<_>>(),
            "weddingProjects": projects,
            "notifications": state.store.notifications_of_user(principal.user_id, 100).await?
                .iter().map(|n| json!({
                    "eventType": n.event_type, "title": n.title, "createdAt": n.created_at,
                })).collect::<Vec<_>>(),
            "loyalty": entity_view(&loyalty_account(&state, principal.user_id).await?),
        }),
    ))
}

async fn request_account_deletion(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    if scoped(&state, DELETION_REQUESTS, principal.user_id)
        .await?
        .iter()
        .any(|e| s(&e.payload, "status") == Some("pending"))
    {
        return Err(ApiError::conflict(
            "DELETION_ALREADY_REQUESTED",
            "Bạn đã có yêu cầu xóa tài khoản đang chờ xử lý.",
        ));
    }
    let entity = create_entity(
        &state,
        DELETION_REQUESTS,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id, "status": "pending",
            "reason": s(&body, "reason").unwrap_or_default(),
            "requestedAt": Utc::now(),
            "note": "Quản trị duyệt rồi ẩn danh hóa; dữ liệu giao dịch giữ theo nghĩa vụ pháp lý/kế toán.",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_deletion_requests(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    Ok(ok(
        &request_id.0,
        items_view(&all(&state, DELETION_REQUESTS).await?),
    ))
}

/// Approve = anonymize the account (name/email/phone cleared, sessions
/// revoked). Transactional records stay for legal/accounting retention;
/// this is deliberately not a hard delete.
async fn approve_deletion_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(request_id_entity): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut entity = get_entity(&state, DELETION_REQUESTS, request_id_entity).await?;
    if s(&entity.payload, "status") != Some("pending") {
        return Err(ApiError::conflict(
            "DELETION_DECIDED",
            "Yêu cầu này đã được xử lý trước đó.",
        ));
    }
    let user_id = entity.scope_id.ok_or_else(ApiError::not_found)?;
    if let Some(mut user) = state.store.user_by_id(user_id).await? {
        "Người dùng đã xóa".clone_into(&mut user.display_name);
        user.email = None;
        user.phone = None;
        "deleted".clone_into(&mut user.status);
        state.store.update_user(&user).await?;
    }
    state.store.revoke_all_refresh_tokens(user_id).await?;
    set(&mut entity.payload, "status", json!("anonymized"));
    set(&mut entity.payload, "approvedBy", json!(principal.user_id));
    set(&mut entity.payload, "approvedAt", json!(Utc::now()));
    let entity = save_entity(&state, &entity).await?;
    audit_op(
        &state,
        None,
        principal.user_id,
        "account.anonymized",
        DELETION_REQUESTS,
        entity.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&entity)))
}

async fn create_push_subscription(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["endpoint"])?;
    // Validate endpoint + keys now (#101) so a malformed subscription
    // fails at registration instead of at first send.
    let (endpoint, _p256dh, _auth) = crate::platform_ext::validate_push_subscription(&body)?;
    let payload = json!({
        "userId": principal.user_id,
        "endpoint": endpoint,
        "keys": body.get("keys").cloned().unwrap_or(json!({})),
        "userAgent": s(&body, "userAgent").unwrap_or_default(),
        "status": "registered",
        "note": if state.config.vapid.is_some() {
            "Đăng ký nhận push; VAPID đã cấu hình, gửi qua /me/push/test hoặc thông báo hệ thống."
        } else {
            "Đăng ký nhận push; gửi push thật cần khóa VAPID của nền tảng (chưa cấu hình)."
        },
    });
    // Re-registering the same endpoint refreshes keys instead of
    // creating a duplicate that would double-notify the device.
    let existing = scoped(&state, PUSH_SUBSCRIPTIONS, principal.user_id)
        .await?
        .into_iter()
        .find(|entity| s(&entity.payload, "endpoint") == Some(endpoint.as_str()));
    let entity = match existing {
        Some(mut entity) => {
            entity.payload = payload;
            save_entity(&state, &entity).await?
        }
        None => create_entity(&state, PUSH_SUBSCRIPTIONS, Some(principal.user_id), payload).await?,
    };
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn list_push_subscriptions(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, PUSH_SUBSCRIPTIONS, principal.user_id).await?),
    ))
}

async fn delete_push_subscription(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(subscription_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let entity = get_scoped(
        &state,
        PUSH_SUBSCRIPTIONS,
        principal.user_id,
        subscription_id,
    )
    .await?;
    state
        .store
        .delete_marketplace_entity(PUSH_SUBSCRIPTIONS, entity.id)
        .await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::memory_cache;
    use crate::config::AppConfig;
    use crate::store::{MemoryStore, SharedStore};
    use crate::{build_app, AppState};
    use axum::body::Body;
    use axum::http::Request;
    use std::sync::Arc;
    use tower::ServiceExt;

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
        call_headers(app, method, uri, token, None, body).await
    }

    async fn call_headers(
        app: &Router,
        method: &str,
        uri: &str,
        token: Option<&str>,
        api_key: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        if let Some(api_key) = api_key {
            builder = builder.header("x-api-key", api_key);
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
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn register(app: &Router, email: &str) -> (String, Uuid) {
        let suffix: u32 = email.bytes().fold(7_u32, |acc, byte| {
            acc.wrapping_mul(31).wrapping_add(u32::from(byte))
        }) % 10_000_000;
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/auth/register",
            None,
            Some(json!({
                "email": email, "phone": format!("092{suffix:07}"),
                "password": "Matkhau123", "displayName": "Người Thử",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "register {email}: {body}");
        (
            body["data"]["accessToken"]
                .as_str()
                .expect("token")
                .to_owned(),
            Uuid::parse_str(body["data"]["user"]["id"].as_str().expect("id")).expect("uuid"),
        )
    }

    async fn make_admin(store: &SharedStore, user_id: Uuid) {
        let mut user = store
            .user_by_id(user_id)
            .await
            .expect("lookup")
            .expect("user exists");
        user.platform_role = Some(ROLE_PLATFORM_ADMIN.to_owned());
        store.update_user(&user).await.expect("promote");
    }

    async fn create_org(app: &Router, token: &str, name: &str) -> String {
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/organizations",
            Some(token),
            Some(json!({ "name": name, "kind": "studio" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "create org: {body}");
        body["data"]["organization"]["id"]
            .as_str()
            .or_else(|| body["data"]["id"].as_str())
            .expect("org id")
            .to_owned()
    }

    async fn insert_booking(
        store: &SharedStore,
        org_id: Uuid,
        couple_id: Uuid,
        total_vnd: i64,
        status: &str,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let now = Utc::now();
        store
            .put_marketplace_entity(MarketplaceEntity {
                kind: BOOKINGS.to_owned(),
                id,
                scope_id: Some(org_id),
                payload: json!({
                    "organizationId": org_id, "coupleUserId": couple_id,
                    "totalVnd": total_vnd, "status": status,
                    "categoryCode": "studio", "eventDate": "2027-05-01",
                }),
                created_at: now,
                updated_at: now,
            })
            .await
            .expect("booking stored");
        id
    }

    #[tokio::test]
    async fn subscription_limits_invoices_and_suspension() {
        let (app, store) = test_app();
        let (owner, owner_id) = register(&app, "owner95@example.com").await;
        let (admin, admin_id) = register(&app, "admin95@example.com").await;
        make_admin(&store, admin_id).await;
        let org_id = create_org(&app, &owner, "Studio 95").await;

        let (status, body) = call(&app, "GET", "/api/v1/subscription-plans", None, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["items"][0]["priceAssumed"], json!(true));

        // Trial subscribe on starter (1 branch). Org creation made branch 1.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/subscription"),
            Some(&owner),
            Some(json!({ "planCode": "starter", "trial": true })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["status"], json!("trial"));
        assert_eq!(body["data"]["limits"]["branches"], json!(1));

        // Second branch exceeds the starter limit.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/branches"),
            Some(&owner),
            Some(json!({ "name": "Chi nhánh 2" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_eq!(body["error"]["code"], json!("PLAN_LIMIT_REACHED"));

        // Upgrade to growth (3 branches) frees capacity + invoice issued.
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/subscription"),
            Some(&owner),
            Some(json!({ "planCode": "growth" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/branches"),
            Some(&owner),
            Some(json!({ "name": "Chi nhánh 2" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/organizations/{org_id}/subscription/invoices"),
            Some(&owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 2);

        // Admin suspends: creation blocked; outsider cannot read subscription.
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/organizations/{org_id}/subscription/status"),
            Some(&admin),
            Some(json!({ "status": "suspended" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/branches"),
            Some(&owner),
            Some(json!({ "name": "Chi nhánh 3" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_eq!(body["error"]["code"], json!("SUBSCRIPTION_SUSPENDED"));
        let (outsider, _) = register(&app, "outsider95@example.com").await;
        let (status, _) = call(
            &app,
            "GET",
            &format!("/api/v1/organizations/{org_id}/subscription"),
            Some(&outsider),
            None,
        )
        .await;
        assert!(status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND);
        let _ = owner_id;
    }

    #[tokio::test]
    async fn referral_attribution_accrual_and_clawback() {
        let (app, store) = test_app();
        let (partner, _) = register(&app, "partner97@example.com").await;
        let (couple, couple_id) = register(&app, "couple97@example.com").await;
        let (vendor, _) = register(&app, "vendor97@example.com").await;
        let (admin, admin_id) = register(&app, "admin97@example.com").await;
        make_admin(&store, admin_id).await;
        let org_id = create_org(&app, &vendor, "Studio 97").await;
        let org_uuid = Uuid::parse_str(&org_id).expect("org uuid");

        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/partner/referral-codes",
            Some(&partner),
            Some(json!({ "code": "BANBE10", "label": "Bạn bè" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");

        // Self-referral is rejected.
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/referrals/claim",
            Some(&partner),
            Some(json!({ "code": "BANBE10" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_eq!(body["error"]["code"], json!("SELF_REFERRAL"));

        let (status, _) = call(
            &app,
            "POST",
            "/api/v1/referrals/claim",
            Some(&couple),
            Some(json!({ "code": "BANBE10" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);

        let booking_id = insert_booking(&store, org_uuid, couple_id, 20_000_000, "confirmed").await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/partner/commissions/accrue",
            Some(&vendor),
            Some(json!({ "bookingId": booking_id })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        // Assumed default 5% of 20tr = 1tr.
        assert_eq!(body["data"]["amountVnd"], json!(1_000_000));
        let commission_id = body["data"]["id"].as_str().expect("id").to_owned();

        // Duplicate accrual rejected; statement shows pending total.
        let (status, _) = call(
            &app,
            "POST",
            "/api/v1/partner/commissions/accrue",
            Some(&vendor),
            Some(json!({ "bookingId": booking_id })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, body) = call(
            &app,
            "GET",
            "/api/v1/partner/statement",
            Some(&partner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["totals"]["pendingVnd"], json!(1_000_000));

        // Clawback on cancellation.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/partner-commissions/{commission_id}/clawback"),
            Some(&admin),
            Some(json!({ "reason": "booking_cancelled" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["status"], json!("clawed_back"));
    }

    #[test]
    fn hmac_and_amount_parsing() {
        // RFC 4231 test case 2.
        assert_eq!(
            hmac_sha256_hex("Jefe", "what do ya want for nothing?"),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        let amounts = parse_amounts("Gói chụp 15tr, album 2.500.000, makeup 500k, 3 người");
        let values: Vec<i64> = amounts.iter().map(|a| i(a, "amountVnd")).collect();
        assert_eq!(values, vec![15_000_000, 2_500_000, 500_000]);
    }

    #[tokio::test]
    async fn api_key_scope_and_webhook_delivery() {
        let (app, _store) = test_app();
        let (owner, _) = register(&app, "owner102@example.com").await;
        let org_id = create_org(&app, &owner, "Studio 102").await;

        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/api-keys"),
            Some(&owner),
            Some(json!({ "name": "ERP", "scopes": ["organization:read"] })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let api_key = body["data"]["apiKey"].as_str().expect("key").to_owned();
        assert!(body["data"].get("keyHash").is_none(), "hash never exposed");

        let (status, _) = call_headers(
            &app,
            "GET",
            "/api/v1/public-api/v1/organization",
            None,
            Some(&api_key),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        // Scope denial: bookings not granted.
        let (status, body) = call_headers(
            &app,
            "GET",
            "/api/v1/public-api/v1/bookings",
            None,
            Some(&api_key),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_eq!(body["error"]["code"], json!("API_SCOPE_DENIED"));

        // Local HTTP receiver captures the signed delivery.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let received = Arc::new(Mutex::new(String::new()));
        let received_clone = Arc::clone(&received);
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = vec![0_u8; 8192];
                let read = socket.read(&mut buffer).await.unwrap_or(0);
                *received_clone
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    String::from_utf8_lossy(&buffer[..read]).into_owned();
                let _ = socket
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok")
                    .await;
            }
        });
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/webhook-endpoints"),
            Some(&owner),
            Some(json!({
                "url": format!("http://localhost:{}/hook", addr.port()),
                "events": ["booking.created"],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let endpoint_id = body["data"]["id"].as_str().expect("id").to_owned();
        let secret = body["data"]["secret"].as_str().expect("secret").to_owned();

        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/webhook-endpoints/{endpoint_id}/test"),
            Some(&owner),
            Some(json!({ "event": "booking.created" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["status"], json!("delivered"), "{body}");
        let payload = body["data"]["payload"].to_string();
        let expected = format!("sha256={}", hmac_sha256_hex(&secret, &payload));
        assert_eq!(body["data"]["signature"], json!(expected));
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        let captured = received
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        assert!(
            captured.contains("x-wedding-hub-signature: sha256="),
            "signed header sent: {captured}"
        );
    }

    #[tokio::test]
    async fn ai_assistant_and_suggestion_approval() {
        let (app, _store) = test_app();
        let (couple, _) = register(&app, "couple99@example.com").await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/wedding-projects",
            Some(&couple),
            Some(json!({
                "title": "Cưới An Bình", "groomName": "An", "brideName": "Bình",
                "weddingDate": "2027-05-01",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let project_id = body["data"]["id"].as_str().expect("project").to_owned();

        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/ai/assistant/messages",
            Some(&couple),
            Some(json!({ "projectId": project_id, "message": "Ngân sách của tôi thế nào?" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["localHeuristic"], json!(true));
        assert!(body["data"]["reply"]
            .as_str()
            .expect("reply")
            .contains("Ngân sách"));

        // Guest suggestion stays pending until approved, then creates rows.
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/ai/import-suggestions",
            Some(&couple),
            Some(json!({
                "kind": "guests", "projectId": project_id,
                "text": "Hộ Nguyễn Văn A, 0901234567, 2\nHộ Trần Thị B, 0912345678, 0",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["status"], json!("pending"));
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 2);
        let suggestion_id = body["data"]["id"].as_str().expect("id").to_owned();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/ai/import-suggestions/{suggestion_id}/approve"),
            Some(&couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["applied"]["createdHouseholds"], json!(2));

        // Quote parsing suggestion.
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/ai/import-suggestions",
            Some(&couple),
            Some(json!({
                "kind": "quote", "projectId": project_id,
                "text": "Chụp ảnh 18tr, makeup 3tr, album 2.500.000",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 3);
    }

    #[tokio::test]
    async fn sponsored_budget_campaign_split_and_loyalty() {
        let (app, store) = test_app();
        let (vendor, _) = register(&app, "vendor96@example.com").await;
        let (couple, couple_id) = register(&app, "couple96@example.com").await;
        let (admin, admin_id) = register(&app, "admin96@example.com").await;
        make_admin(&store, admin_id).await;
        let org_id = create_org(&app, &vendor, "Studio 96").await;
        let org_uuid = Uuid::parse_str(&org_id).expect("uuid");

        // Sponsored: vendor request -> admin approve -> clicks burn budget.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/sponsored-placements"),
            Some(&vendor),
            Some(json!({
                "title": "Studio nổi bật", "placement": "search_top",
                "budgetVnd": 10000, "costPerClickVnd": 5000,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let placement_id = body["data"]["id"].as_str().expect("id").to_owned();
        let (status, body) = call(
            &app,
            "GET",
            "/api/v1/marketplace/sponsored?placement=search_top",
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 0);
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/sponsored-placements/{placement_id}/decide"),
            Some(&admin),
            Some(json!({ "decision": "approve" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        for _ in 0..2 {
            let (status, _) = call(
                &app,
                "POST",
                &format!("/api/v1/sponsored-placements/{placement_id}/click"),
                None,
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
        }
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/sponsored-placements/{placement_id}/click"),
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "budget exhausted: {body}");

        // Campaign co-funding split 50/50.
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/admin/platform-campaigns",
            Some(&admin),
            Some(json!({
                "title": "Mùa cưới", "discountPercent": 10,
                "platformSharePercent": 50,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let campaign_id = body["data"]["id"].as_str().expect("id").to_owned();
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/platform-campaigns/{campaign_id}/opt-in"),
            Some(&vendor),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/platform-campaigns/{campaign_id}/redeem"),
            Some(&couple),
            Some(json!({ "organizationId": org_id, "amountVnd": 10_000_000 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["discountVnd"], json!(1_000_000));
        assert_eq!(body["data"]["platformCostVnd"], json!(500_000));
        assert_eq!(body["data"]["vendorCostVnd"], json!(500_000));

        // Loyalty: completed booking earns, redeem issues voucher.
        let booking_id = insert_booking(&store, org_uuid, couple_id, 30_000_000, "completed").await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/admin/loyalty/accrue",
            Some(&admin),
            Some(json!({ "bookingId": booking_id })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["points"], json!(300));
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/me/loyalty/redeem",
            Some(&couple),
            Some(json!({ "points": 100 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["valueVnd"], json!(100_000));
        assert_eq!(body["data"]["remainingPoints"], json!(200));
    }

    #[tokio::test]
    async fn admin_fraud_flags_export_and_deletion() {
        let (app, store) = test_app();
        let (admin, admin_id) = register(&app, "admin112@example.com").await;
        make_admin(&store, admin_id).await;
        let (user, user_id) = register(&app, "user112@example.com").await;

        // Seed duplicate leads to trigger a fraud signal.
        let now = Utc::now();
        for _ in 0..3 {
            store
                .put_marketplace_entity(MarketplaceEntity {
                    kind: VENDOR_LEADS.to_owned(),
                    id: Uuid::new_v4(),
                    scope_id: Some(Uuid::new_v4()),
                    payload: json!({ "phone": "0909999999", "status": "new" }),
                    created_at: now,
                    updated_at: now,
                })
                .await
                .expect("lead");
        }
        let (status, body) = call(
            &app,
            "GET",
            "/api/v1/admin/fraud-signals",
            Some(&admin),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let items = body["data"]["items"].as_array().expect("items").clone();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["kind"], json!("duplicate_lead"));
        let signal_id = items[0]["id"].as_str().expect("id").to_owned();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/fraud-signals/{signal_id}/decide"),
            Some(&admin),
            Some(json!({ "decision": "dismiss" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["status"], json!("dismissed"));

        // Non-admin is denied admin surfaces.
        let (status, _) = call(
            &app,
            "GET",
            "/api/v1/admin/executive-report",
            Some(&user),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        let (status, body) = call(
            &app,
            "PUT",
            "/api/v1/admin/feature-flags",
            Some(&admin),
            Some(json!({ "flags": { "loyalty": false } })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["flags"]["loyalty"], json!(false));
        assert_eq!(body["data"]["flags"]["publicApi"], json!(true));

        // Export then deletion workflow anonymizes the account.
        let (status, body) = call(&app, "GET", "/api/v1/me/data-export", Some(&user), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["user"]["email"], json!("user112@example.com"));
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/me/account-deletion-request",
            Some(&user),
            Some(json!({ "reason": "không dùng nữa" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let request_id = body["data"]["id"].as_str().expect("id").to_owned();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/account-deletion-requests/{request_id}/approve"),
            Some(&admin),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["status"], json!("anonymized"));
        let anonymized = store
            .user_by_id(user_id)
            .await
            .expect("lookup")
            .expect("user");
        assert_eq!(anonymized.email, None);
        assert_eq!(anonymized.status, "deleted");
    }
}
