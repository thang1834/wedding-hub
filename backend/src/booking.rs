//! Booking & commerce (GĐ3, features #53-#72): bookable resources with
//! working hours/blackouts/buffers, expiring holds, atomic
//! anti-double-booking, versioned quote approval (#58, wiring #33 vendor
//! tracking), bookings with a state machine, electronic contracts with
//! OTP signing, multi-milestone payment schedules distinguishing
//! deposit / prepayment / remaining / security deposit (#60, #63),
//! per-receivable `VietQR` (#61), bank reconciliation (#62), cancellation
//! refunds by policy tier + credit (#65), invoices (#66), platform /
//! partner commission with clawback (#67, #68), waitlist (#69), onsite
//! extras (#70), disputes (#71) and settlement documents (#72).
//! Completing a booking records the completion registry row that
//! unlocks the couple's review (feature #42).
//!
//! Money model (open decision, assumed default): the couple pays the
//! vendor directly into the vendor's own bank account; the platform
//! never holds couple funds. Ledger entries only record movements.
//!
//! OPEN decisions are vendor/platform configuration, never hard-coded
//! commitments. Assumed defaults (policy-doc proposals, labelled
//! `assumedDefaults: true` until a vendor saves its own policy):
//! hold 48h (max 1 extension), deposit 30%, prepayment 50% due 7 days
//! before the event, remaining on the event day, cancellation refund
//! tiers >90d:100%, 61-90:80%, 31-60:50%, 15-30:30%, 8-14:10%,
//! <=7:0%, platform commission 5%, partner split 0%, four-eyes refund
//! threshold 5,000,000 VND, free reschedule from 60 days before,
//! asset-deposit percent 0 (explicit `assetDepositVnd` per booking).
//! The policy snapshot taken at booking creation is what refunds and
//! contracts apply, even if the vendor later edits its policy.
//!
//! Storage follows the GĐ1/GĐ2 JSONB aggregate pattern: one table per
//! kind (migration 0005), `scope_id` is the vendor organization;
//! bookings also carry payload `weddingProjectId` + `coupleUserId`.
//! Cross-tenant / other-couple ids answer `NOT_FOUND`, organization
//! endpoints answer `NOT_A_MEMBER`, matching marketplace conventions.

use crate::audit;
use crate::auth::{hash_token, AuthUser};
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::{BookingCompletion, MarketplaceEntity, PlanningEntity};
use crate::notifications;
use crate::rbac::{
    Principal, ROLE_PLATFORM_ADMIN, ROLE_VENDOR_MANAGER, ROLE_VENDOR_OWNER, ROLE_VENDOR_STAFF,
};
use crate::routes::RequestId;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Timelike, Utc, Weekday};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fmt::Write as _;
use uuid::Uuid;

const RESOURCES: &str = "bookable_resources";
const BLACKOUTS: &str = "blackout_periods";
const POLICIES: &str = "booking_policies";
const HOLDS: &str = "holds";
const BOOKINGS: &str = "bookings";
const CHANGE_REQUESTS: &str = "booking_change_requests";
const CONTRACTS: &str = "contracts";
const RECEIVABLES: &str = "receivables";
const BANK_TRANSACTIONS: &str = "bank_transactions";
const RECONCILIATION_CASES: &str = "reconciliation_cases";
const REFUNDS: &str = "refunds";
const INVOICES: &str = "invoices";
const COMMISSIONS: &str = "commissions";
const PAYOUTS: &str = "payouts";
const WAITLIST: &str = "waitlist_entries";
const DISPUTES: &str = "disputes";
const LEDGER: &str = "ledger_entries";
const SETTLEMENT_DOCUMENTS: &str = "settlement_documents";
const RESERVATIONS: &str = "resource_reservations";
// GĐ2 kinds read/written here for quote approval + coupon redemption.
const QUOTE_REQUESTS: &str = "quote_requests";
const VENDOR_QUOTES: &str = "vendor_quotes";
const COUPONS: &str = "coupons";
const COUPON_REDEMPTIONS: &str = "coupon_redemptions";

const ORG_OWNER: &[&str] = &[ROLE_VENDOR_OWNER];
const ORG_MANAGERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER];
const ORG_MEMBERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER, ROLE_VENDOR_STAFF];

const RESOURCE_KINDS: &[&str] = &[
    "staff",
    "hall",
    "studio_room",
    "dress",
    "car",
    "equipment",
    "other",
];
const RECEIVABLE_KINDS: &[&str] = &["deposit", "prepayment", "remaining", "security_deposit"];
const BOOKING_STATES: &[&str] = &[
    "inquiry",
    "held",
    "deposit_pending",
    "confirmed",
    "in_progress",
    "completed",
    "cancelled",
    "no_show",
    "disputed",
];

pub fn router() -> Router<AppState> {
    Router::new()
        // Resources, blackouts, availability, policy (#53, #54, #60)
        .route(
            "/api/v1/organizations/{id}/resources",
            get(list_resources).post(create_resource),
        )
        .route(
            "/api/v1/organizations/{id}/resources/{resource_id}",
            patch(patch_resource),
        )
        .route(
            "/api/v1/organizations/{id}/blackout-periods",
            get(list_blackouts).post(create_blackout),
        )
        .route(
            "/api/v1/organizations/{id}/blackout-periods/{blackout_id}",
            axum::routing::delete(delete_blackout),
        )
        .route("/api/v1/organizations/{id}/availability", get(availability))
        .route(
            "/api/v1/organizations/{id}/booking-policy",
            get(get_policy).put(put_policy),
        )
        // Holds (#54, #55)
        .route("/api/v1/holds", post(create_hold))
        .route("/api/v1/holds/{id}", get(get_hold).delete(delete_hold))
        .route("/api/v1/holds/{id}/extend", post(extend_hold))
        // Quotes: detail, approve/reject, versions (#58, wiring #33)
        .route("/api/v1/quotes/{id}", get(get_quote))
        .route("/api/v1/quotes/{id}/approve", post(approve_quote))
        .route("/api/v1/quotes/{id}/reject", post(reject_quote))
        .route("/api/v1/quotes/{id}/send", post(send_quote))
        .route(
            "/api/v1/quotes/{id}/versions",
            get(list_quote_versions).post(create_quote_version),
        )
        .route("/api/v1/organizations/{id}/quotes", get(list_org_quotes))
        // Bookings + state machine (#56, #57)
        .route("/api/v1/bookings", post(create_booking).get(list_bookings))
        .route("/api/v1/bookings/{id}", get(get_booking))
        .route("/api/v1/bookings/{id}/transition", post(transition_booking))
        .route("/api/v1/bookings/{id}/complete", post(complete_booking))
        .route("/api/v1/bookings/{id}/accept", post(accept_booking))
        // Contracts (#59)
        .route("/api/v1/bookings/{id}/contract", post(create_contract))
        .route(
            "/api/v1/contracts/{id}",
            get(get_contract).patch(patch_contract),
        )
        .route("/api/v1/contracts/{id}/otp", post(contract_otp))
        .route("/api/v1/contracts/{id}/sign", post(sign_contract))
        .route("/api/v1/contracts/{id}/appendices", post(create_appendix))
        .route(
            "/api/v1/contracts/{id}/appendices/{appendix_id}/sign",
            post(sign_appendix),
        )
        // Payment schedule, VietQR, reconciliation (#60-#63)
        .route(
            "/api/v1/bookings/{id}/payment-schedule",
            get(get_payment_schedule).post(post_payment_schedule),
        )
        .route("/api/v1/receivables/{id}", get(get_receivable))
        .route("/api/v1/receivables/{id}/vietqr", get(receivable_vietqr))
        .route(
            "/api/v1/receivables/{id}/manual-payments",
            post(manual_payment),
        )
        .route(
            "/api/v1/organizations/{id}/bank-transactions",
            get(list_bank_transactions).post(create_bank_transaction),
        )
        .route(
            "/api/v1/organizations/{id}/reconciliation-cases",
            get(list_reconciliation_cases),
        )
        .route(
            "/api/v1/organizations/{id}/reconciliation-cases/{case_id}/resolve",
            post(resolve_reconciliation_case),
        )
        .route(
            "/api/v1/organizations/{id}/receivables",
            get(list_org_receivables),
        )
        .route(
            "/api/v1/organizations/{id}/payment-reminders/run",
            post(run_payment_reminders),
        )
        .route(
            "/api/v1/organizations/{id}/ledger-entries",
            get(list_ledger_entries),
        )
        // Cancel / reschedule / refunds (#64, #65)
        .route(
            "/api/v1/bookings/{id}/cancel-requests",
            post(create_cancel_request),
        )
        .route(
            "/api/v1/bookings/{id}/reschedule-requests",
            post(create_reschedule_request),
        )
        .route(
            "/api/v1/bookings/{id}/change-requests",
            get(list_change_requests),
        )
        .route(
            "/api/v1/bookings/{id}/change-requests/{change_id}/decide",
            post(decide_change_request),
        )
        .route("/api/v1/bookings/{id}/refunds", post(create_booking_refund))
        .route("/api/v1/refunds/{id}", get(get_refund))
        .route("/api/v1/refunds/{id}/approve", post(approve_refund))
        .route("/api/v1/refunds/{id}/pay", post(pay_refund))
        .route("/api/v1/admin/refunds", get(admin_list_refunds))
        // Waitlist, onsite extras (#69, #70)
        .route(
            "/api/v1/waitlist-entries",
            post(create_waitlist_entry).get(list_own_waitlist),
        )
        .route(
            "/api/v1/organizations/{id}/waitlist-entries",
            get(list_org_waitlist),
        )
        .route(
            "/api/v1/bookings/{id}/onsite-extras",
            post(create_onsite_extra),
        )
        .route(
            "/api/v1/bookings/{id}/onsite-extras/{extra_id}/confirm",
            post(confirm_onsite_extra),
        )
        // Invoices, settlement documents (#66, #72)
        .route(
            "/api/v1/bookings/{id}/invoices",
            get(list_invoices).post(create_invoice),
        )
        .route("/api/v1/invoices/{id}/adjust", post(adjust_invoice))
        .route(
            "/api/v1/bookings/{id}/settlement-documents",
            get(list_settlement_documents).post(create_settlement_document),
        )
        // Commission, statement, payouts (#67, #68)
        .route(
            "/api/v1/organizations/{id}/commissions",
            get(list_commissions),
        )
        .route(
            "/api/v1/organizations/{id}/commission-statement",
            get(commission_statement),
        )
        .route(
            "/api/v1/organizations/{id}/payouts",
            get(list_payouts).post(create_payout),
        )
        // Disputes (#71)
        .route(
            "/api/v1/bookings/{id}/disputes",
            get(list_booking_disputes).post(create_dispute),
        )
        .route("/api/v1/admin/disputes", get(admin_list_disputes))
        .route("/api/v1/admin/dispute-cases", get(admin_list_disputes))
        .route(
            "/api/v1/admin/disputes/{id}/resolve",
            post(admin_resolve_dispute),
        )
        .route(
            "/api/v1/admin/dispute-cases/{id}/resolve",
            post(admin_resolve_dispute),
        )
}

// ---------------------------------------------------------------------------
// Payload helpers (same conventions as marketplace.rs / planning.rs)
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

fn merge_patch(payload: &mut Value, patch: &Value, allowed: &[&str]) {
    if let (Some(object), Some(patch_object)) = (payload.as_object_mut(), patch.as_object()) {
        for (key, value) in patch_object {
            if allowed.contains(&key.as_str()) {
                object.insert(key.clone(), value.clone());
            }
        }
    }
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

fn require_datetime(payload: &Value, field: &str) -> ApiResult<DateTime<Utc>> {
    parse_datetime(s(payload, field)).ok_or_else(|| {
        ApiError::validation(
            field,
            "INVALID_VALUE",
            "Thời gian không hợp lệ (định dạng ISO 8601).",
        )
    })
}

fn require_interval(
    payload: &Value,
    start_field: &str,
    end_field: &str,
) -> ApiResult<(DateTime<Utc>, DateTime<Utc>)> {
    let start = require_datetime(payload, start_field)?;
    let end = require_datetime(payload, end_field)?;
    if end <= start {
        return Err(ApiError::validation(
            end_field,
            "INVALID_VALUE",
            "Thời gian kết thúc phải sau thời gian bắt đầu.",
        ));
    }
    Ok((start, end))
}

/// Integer VND percent of an amount, rounded half away from zero via
/// text formatting so no silent `as` conversion can truncate.
fn percent_of(amount_vnd: i64, percent: f64) -> i64 {
    let amount: f64 = amount_vnd.to_string().parse().unwrap_or(0.0);
    format!("{:.0}", (amount * percent / 100.0).round())
        .parse()
        .unwrap_or(0)
}

fn money_from_float(value: f64) -> i64 {
    format!("{:.0}", value.round()).parse().unwrap_or(0)
}

/// Refund percent for a cancellation `days_before` whole days ahead of
/// the event, from policy tiers `[{minDaysBefore, refundPercent}]`.
/// The tier with the largest `minDaysBefore` not exceeding the days
/// left applies; assumed default tiers encode >90:100, 61-90:80,
/// 31-60:50, 15-30:30, 8-14:10, <=7:0.
fn refund_percent_for_days(tiers: &[Value], days_before: i64) -> f64 {
    let mut best: Option<(i64, f64)> = None;
    for tier in tiers {
        let min_days = i(tier, "minDaysBefore");
        if days_before >= min_days && best.is_none_or(|(best_min, _)| min_days >= best_min) {
            best = Some((min_days, f(tier, "refundPercent")));
        }
    }
    best.map_or(0.0, |(_, percent)| percent)
}

// ---------------------------------------------------------------------------
// Entity access / audit / notify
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

async fn audit_booking(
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

async fn notify_user(
    state: &AppState,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    event_type: &str,
    detail: &str,
) {
    let _ = notifications::notify(
        state,
        user_id,
        organization_id,
        event_type,
        &[("detail", detail)],
    )
    .await;
}

async fn notify_org_managers(
    state: &AppState,
    organization_id: Uuid,
    event_type: &str,
    detail: &str,
) {
    if let Ok(memberships) = state.store.memberships_of_org(organization_id).await {
        for membership in memberships {
            if membership.status == "active" && ORG_MANAGERS.contains(&membership.role.as_str()) {
                notify_user(
                    state,
                    membership.user_id,
                    Some(organization_id),
                    event_type,
                    detail,
                )
                .await;
            }
        }
    }
}

/// Generic entity view: payload + id/scope/timestamps. Secrets that must
/// never leave the server (contract OTP hash) are stripped.
fn entity_view(entity: &MarketplaceEntity) -> Value {
    let mut view = entity.payload.clone();
    if let Some(object) = view.as_object_mut() {
        object.insert("id".to_owned(), json!(entity.id));
        object
            .entry("organizationId".to_owned())
            .or_insert_with(|| json!(entity.scope_id));
        object.insert("createdAt".to_owned(), json!(entity.created_at));
        object.insert("updatedAt".to_owned(), json!(entity.updated_at));
        object.remove("otpHash");
    }
    view
}

fn items_view(entities: &[MarketplaceEntity]) -> Value {
    json!({ "items": entities.iter().map(entity_view).collect::<Vec<_>>() })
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

async fn require_org_exists(state: &AppState, organization_id: Uuid) -> ApiResult<()> {
    if state
        .store
        .organization_by_id(organization_id)
        .await?
        .is_some()
    {
        Ok(())
    } else {
        Err(ApiError::not_found())
    }
}

/// Wedding-project editor check mirroring marketplace/planning (#16):
/// owner or partner may act; family members and outsiders may not.
async fn require_project_editor(
    state: &AppState,
    project_id: Uuid,
    user_id: Uuid,
) -> ApiResult<()> {
    let project = state
        .store
        .planning_entity("wedding_projects", project_id)
        .await?
        .filter(|entity| !b(&entity.payload, "deleted"))
        .ok_or_else(ApiError::not_found)?;
    if uuid_of(&project.payload, "ownerUserId") == Some(user_id) {
        return Ok(());
    }
    let members = state
        .store
        .planning_entities("project_members", project_id)
        .await?;
    let editor = members.iter().any(|entity| {
        uuid_of(&entity.payload, "userId") == Some(user_id)
            && s(&entity.payload, "status").unwrap_or("active") == "active"
            && matches!(s(&entity.payload, "role"), Some("owner" | "partner"))
    });
    if editor {
        Ok(())
    } else {
        Err(ApiError::not_a_member())
    }
}

/// Which side of a booking/hold/contract the caller is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Party {
    Couple,
    Vendor,
    Admin,
}

fn booking_party(principal: &Principal, booking: &MarketplaceEntity) -> Option<Party> {
    if uuid_of(&booking.payload, "coupleUserId") == Some(principal.user_id) {
        Some(Party::Couple)
    } else if booking
        .scope_id
        .is_some_and(|org_id| principal.role_in_org(org_id).is_some())
    {
        Some(Party::Vendor)
    } else if is_admin(principal) {
        Some(Party::Admin)
    } else {
        None
    }
}

async fn load_booking_party(
    state: &AppState,
    principal: &Principal,
    booking_id: Uuid,
) -> ApiResult<(MarketplaceEntity, Party)> {
    let booking = get_entity(state, BOOKINGS, booking_id).await?;
    match booking_party(principal, &booking) {
        Some(party) => Ok((booking, party)),
        // Another couple / another vendor: indistinguishable from missing.
        None => Err(ApiError::not_found()),
    }
}

fn org_of(entity: &MarketplaceEntity) -> ApiResult<Uuid> {
    entity.scope_id.ok_or_else(ApiError::not_found)
}

// ---------------------------------------------------------------------------
// Booking policy (assumed defaults, vendor-configurable)
// ---------------------------------------------------------------------------

/// Assumed default policy from the policy-doc proposals. Every number
/// here is an OPEN decision for the owner to chốt; vendors override via
/// PUT booking-policy and bookings snapshot the policy they used.
fn default_policy(organization_id: Uuid) -> Value {
    json!({
        "organizationId": organization_id,
        "depositPercent": 30,
        "prepayPercent": 50,
        "holdHours": 48,
        "holdMinutes": null,
        "holdExtendMax": 1,
        "cancellationTiers": [
            { "minDaysBefore": 91, "refundPercent": 100 },
            { "minDaysBefore": 61, "refundPercent": 80 },
            { "minDaysBefore": 31, "refundPercent": 50 },
            { "minDaysBefore": 15, "refundPercent": 30 },
            { "minDaysBefore": 8, "refundPercent": 10 },
            { "minDaysBefore": 0, "refundPercent": 0 },
        ],
        // Assumed 5% platform commission; partner split assumed 0%.
        "commissionPercent": 5,
        "partnerPercent": 0,
        // Assumed four-eyes threshold for refund approval.
        "fourEyesThresholdVnd": 5_000_000,
        "assetDepositPercent": 0,
        "bankBin": "",
        "bankAccountNo": "",
        "bankAccountName": "",
        "rescheduleFreeDays": 60,
        "policyNote": "Chính sách mặc định giả định (chờ chủ dự án chốt): giữ lịch 48 giờ, cọc 30%, hoàn theo bậc thời gian. Cặp đôi trả thẳng cho nhà cung cấp, nền tảng không giữ tiền.",
        "assumedDefaults": true,
    })
}

async fn policy_of(state: &AppState, organization_id: Uuid) -> ApiResult<Value> {
    let stored = all(state, POLICIES)
        .await?
        .into_iter()
        .find(|policy| policy.scope_id == Some(organization_id));
    Ok(match stored {
        Some(policy) => policy.payload,
        None => default_policy(organization_id),
    })
}

fn hold_duration(policy: &Value) -> Duration {
    // holdMinutes exists so short holds (and tests) can configure
    // sub-hour expiry; otherwise holdHours (assumed default 48).
    match policy.get("holdMinutes").and_then(Value::as_i64) {
        Some(minutes) => Duration::minutes(minutes.max(0)),
        None => Duration::hours(i(policy, "holdHours").max(0)),
    }
}

const POLICY_FIELDS: &[&str] = &[
    "depositPercent",
    "prepayPercent",
    "holdHours",
    "holdMinutes",
    "holdExtendMax",
    "cancellationTiers",
    "commissionPercent",
    "partnerPercent",
    "fourEyesThresholdVnd",
    "assetDepositPercent",
    "bankBin",
    "bankAccountNo",
    "bankAccountName",
    "rescheduleFreeDays",
    "policyNote",
];

fn validate_policy(policy: &Value) -> ApiResult<()> {
    for field in [
        "depositPercent",
        "prepayPercent",
        "commissionPercent",
        "partnerPercent",
        "assetDepositPercent",
    ] {
        let value = f(policy, field);
        if !(0.0..=100.0).contains(&value) {
            return Err(ApiError::validation(
                field,
                "INVALID_VALUE",
                "Tỷ lệ phần trăm phải từ 0 đến 100.",
            ));
        }
    }
    if i(policy, "holdHours") < 0 || i(policy, "holdExtendMax") < 0 {
        return Err(ApiError::validation(
            "holdHours",
            "INVALID_VALUE",
            "Thời hạn giữ lịch không được âm.",
        ));
    }
    if i(policy, "fourEyesThresholdVnd") < 0 {
        return Err(ApiError::validation(
            "fourEyesThresholdVnd",
            "INVALID_VALUE",
            "Ngưỡng duyệt bốn mắt không được âm.",
        ));
    }
    for tier in arr(policy, "cancellationTiers") {
        let percent = f(tier, "refundPercent");
        if i(tier, "minDaysBefore") < 0 || !(0.0..=100.0).contains(&percent) {
            return Err(ApiError::validation(
                "cancellationTiers",
                "INVALID_VALUE",
                "Bậc hoàn tiền không hợp lệ.",
            ));
        }
    }
    Ok(())
}

async fn get_policy(
    State(state): State<AppState>,
    AuthUser(_principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    // Couples must see deposit/refund terms before paying, so any
    // logged-in user may read a vendor's policy (incl. bank account
    // used for VietQR); only owner/manager may change it.
    require_org_exists(&state, organization_id).await?;
    Ok(ok(&request_id.0, policy_of(&state, organization_id).await?))
}

async fn put_policy(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut policy = policy_of(&state, organization_id).await?;
    merge_patch(&mut policy, &body, POLICY_FIELDS);
    set(&mut policy, "organizationId", json!(organization_id));
    // A saved policy is the vendor's own configuration, no longer the
    // assumed defaults.
    set(&mut policy, "assumedDefaults", json!(false));
    validate_policy(&policy)?;
    let existing = all(&state, POLICIES)
        .await?
        .into_iter()
        .find(|entity| entity.scope_id == Some(organization_id));
    let saved = match existing {
        Some(mut entity) => {
            entity.payload = policy;
            save_entity(&state, &entity).await?
        }
        None => create_entity(&state, POLICIES, Some(organization_id), policy).await?,
    };
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "booking_policy.update",
        "booking_policy",
        saved.id,
        json!({}),
    )
    .await;
    Ok(ok(&request_id.0, saved.payload))
}

// ---------------------------------------------------------------------------
// Resources, blackouts, availability (#53)
// ---------------------------------------------------------------------------

const RESOURCE_FIELDS: &[&str] = &[
    "name",
    "kind",
    "capacity",
    "bufferBeforeMinutes",
    "bufferAfterMinutes",
    "workingHours",
    "active",
    "branchId",
    "note",
];

fn validate_resource(payload: &Value) -> ApiResult<()> {
    require_fields(payload, &["name"])?;
    require_enum(payload, "kind", RESOURCE_KINDS, "other")?;
    if i(payload, "bufferBeforeMinutes") < 0 || i(payload, "bufferAfterMinutes") < 0 {
        return Err(ApiError::validation(
            "bufferBeforeMinutes",
            "INVALID_VALUE",
            "Thời gian đệm không được âm.",
        ));
    }
    if i(payload, "capacity") < 0 {
        return Err(ApiError::validation(
            "capacity",
            "INVALID_VALUE",
            "Sức chứa không được âm.",
        ));
    }
    Ok(())
}

async fn list_resources(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let items: Vec<_> = all(&state, RESOURCES)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn create_resource(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut payload = json!({
        "organizationId": organization_id,
        "kind": "other",
        "capacity": 0,
        "bufferBeforeMinutes": 0,
        "bufferAfterMinutes": 0,
        "workingHours": null,
        "active": true,
    });
    merge_patch(&mut payload, &body, RESOURCE_FIELDS);
    validate_resource(&payload)?;
    let resource = create_entity(&state, RESOURCES, Some(organization_id), payload).await?;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "resource.create",
        "bookable_resource",
        resource.id,
        json!({ "kind": s(&resource.payload, "kind") }),
    )
    .await;
    Ok(created(&request_id.0, entity_view(&resource)))
}

async fn patch_resource(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, resource_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut resource = get_scoped(&state, RESOURCES, organization_id, resource_id).await?;
    merge_patch(&mut resource.payload, &body, RESOURCE_FIELDS);
    validate_resource(&resource.payload)?;
    let resource = save_entity(&state, &resource).await?;
    Ok(ok(&request_id.0, entity_view(&resource)))
}

async fn list_blackouts(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let items: Vec<_> = all(&state, BLACKOUTS)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn create_blackout(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let (starts_at, ends_at) = require_interval(&body, "startsAt", "endsAt")?;
    let resource_id = uuid_of(&body, "resourceId");
    if let Some(resource_id) = resource_id {
        get_scoped(&state, RESOURCES, organization_id, resource_id).await?;
    }
    let blackout = create_entity(
        &state,
        BLACKOUTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "resourceId": resource_id,
            "startsAt": starts_at,
            "endsAt": ends_at,
            "reason": s(&body, "reason").unwrap_or_default(),
        }),
    )
    .await?;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "blackout.create",
        "blackout_period",
        blackout.id,
        json!({ "resourceId": resource_id }),
    )
    .await;
    Ok(created(&request_id.0, entity_view(&blackout)))
}

async fn delete_blackout(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, blackout_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    get_scoped(&state, BLACKOUTS, organization_id, blackout_id).await?;
    state
        .store
        .delete_marketplace_entity(BLACKOUTS, blackout_id)
        .await?;
    Ok(ok(
        &request_id.0,
        json!({ "deleted": true, "id": blackout_id }),
    ))
}

fn overlaps(
    a_start: DateTime<Utc>,
    a_end: DateTime<Utc>,
    b_start: DateTime<Utc>,
    b_end: DateTime<Utc>,
) -> bool {
    a_start < b_end && b_start < a_end
}

/// Is `[start, end)` inside the resource's working hours? No
/// workingHours (or an empty object) means unrestricted. Times are
/// interpreted in UTC as supplied; a day with no windows is closed.
fn within_working_hours(resource: &Value, start: DateTime<Utc>, end: DateTime<Utc>) -> bool {
    let Some(hours) = resource.get("workingHours").filter(|v| v.is_object()) else {
        return true;
    };
    if hours.as_object().is_some_and(serde_json::Map::is_empty) {
        return true;
    }
    let day_key = match start.weekday() {
        Weekday::Mon => "mon",
        Weekday::Tue => "tue",
        Weekday::Wed => "wed",
        Weekday::Thu => "thu",
        Weekday::Fri => "fri",
        Weekday::Sat => "sat",
        Weekday::Sun => "sun",
    };
    let start_minutes = i64::from(start.hour()) * 60 + i64::from(start.minute());
    // End on a later day can only fit a window ending at 24:00 that day.
    let end_minutes = if end.date_naive() == start.date_naive() {
        i64::from(end.hour()) * 60 + i64::from(end.minute())
    } else if end.time() == chrono::NaiveTime::MIN
        && end.date_naive() == start.date_naive() + Duration::days(1)
    {
        24 * 60
    } else {
        return false;
    };
    let parse_hm = |raw: Option<&str>| -> Option<i64> {
        let raw = raw?;
        let (hour, minute) = raw.split_once(':')?;
        Some(hour.parse::<i64>().ok()? * 60 + minute.parse::<i64>().ok()?)
    };
    arr(hours, day_key).iter().any(|window| {
        match (parse_hm(s(window, "start")), parse_hm(s(window, "end"))) {
            (Some(window_start), Some(window_end)) => {
                start_minutes >= window_start && end_minutes <= window_end
            }
            _ => false,
        }
    })
}

/// Conflicts for one resource over a raw interval: active reservations
/// (compared on their buffered intervals against this interval plus
/// this resource's buffers), blackouts and working hours.
/// `exclude_booking_id` ignores that booking's own reservations (used
/// by reschedule checks).
async fn resource_conflicts(
    state: &AppState,
    organization_id: Uuid,
    resource: &MarketplaceEntity,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    exclude_booking_id: Option<Uuid>,
) -> ApiResult<Vec<Value>> {
    let buffered_start = start - Duration::minutes(i(&resource.payload, "bufferBeforeMinutes"));
    let buffered_end = end + Duration::minutes(i(&resource.payload, "bufferAfterMinutes"));
    let mut conflicts = Vec::new();
    for reservation in all(state, RESERVATIONS).await? {
        if s(&reservation.payload, "status") != Some("active")
            || uuid_of(&reservation.payload, "resourceId") != Some(resource.id)
        {
            continue;
        }
        if exclude_booking_id.is_some()
            && uuid_of(&reservation.payload, "bookingId") == exclude_booking_id
        {
            continue;
        }
        let (Some(res_start), Some(res_end)) = (
            parse_datetime(s(&reservation.payload, "startsAt")),
            parse_datetime(s(&reservation.payload, "endsAt")),
        ) else {
            continue;
        };
        if overlaps(buffered_start, buffered_end, res_start, res_end) {
            conflicts.push(json!({
                "type": "reservation",
                "startsAt": res_start,
                "endsAt": res_end,
                "reservationId": reservation.id,
            }));
        }
    }
    for blackout in all(state, BLACKOUTS).await? {
        if blackout.scope_id != Some(organization_id) {
            continue;
        }
        let blackout_resource = uuid_of(&blackout.payload, "resourceId");
        if blackout_resource.is_some() && blackout_resource != Some(resource.id) {
            continue;
        }
        let (Some(black_start), Some(black_end)) = (
            parse_datetime(s(&blackout.payload, "startsAt")),
            parse_datetime(s(&blackout.payload, "endsAt")),
        ) else {
            continue;
        };
        if overlaps(start, end, black_start, black_end) {
            conflicts.push(json!({
                "type": "blackout",
                "startsAt": black_start,
                "endsAt": black_end,
                "blackoutId": blackout.id,
                "reason": s(&blackout.payload, "reason").unwrap_or_default(),
            }));
        }
    }
    if !within_working_hours(&resource.payload, start, end) {
        conflicts.push(json!({
            "type": "outside_working_hours",
            "startsAt": start,
            "endsAt": end,
        }));
    }
    Ok(conflicts)
}

fn resource_unavailable(conflicts: &[Value]) -> ApiError {
    ApiError::conflict(
        "RESOURCE_UNAVAILABLE",
        "Tài nguyên đã có lịch hoặc nằm ngoài giờ làm việc trong khoảng thời gian này.",
    )
    .with_details(json!(conflicts))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AvailabilityQuery {
    resource_id: Option<Uuid>,
    from: Option<String>,
    to: Option<String>,
}

async fn availability(
    State(state): State<AppState>,
    AuthUser(_principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Query(query): Query<AvailabilityQuery>,
) -> ApiResult<Response> {
    require_org_exists(&state, organization_id).await?;
    expire_holds(&state, Some(organization_id)).await?;
    let parse_query =
        |raw: Option<&str>| raw.and_then(|value| parse_datetime(Some(&value.replace(' ', "+"))));
    let from = parse_query(query.from.as_deref()).ok_or_else(|| {
        ApiError::validation("from", "INVALID_VALUE", "Thời gian bắt đầu không hợp lệ.")
    })?;
    let to = parse_query(query.to.as_deref()).ok_or_else(|| {
        ApiError::validation("to", "INVALID_VALUE", "Thời gian kết thúc không hợp lệ.")
    })?;
    if to <= from {
        return Err(ApiError::validation(
            "to",
            "INVALID_VALUE",
            "Thời gian kết thúc phải sau thời gian bắt đầu.",
        ));
    }
    let resources: Vec<_> = all(&state, RESOURCES)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .filter(|entity| query.resource_id.is_none_or(|id| entity.id == id))
        .collect();
    if query.resource_id.is_some() && resources.is_empty() {
        return Err(ApiError::not_found());
    }
    let mut items = Vec::new();
    for resource in &resources {
        let conflicts =
            resource_conflicts(&state, organization_id, resource, from, to, None).await?;
        items.push(json!({
            "resourceId": resource.id,
            "resourceName": s(&resource.payload, "name").unwrap_or_default(),
            "available": b(&resource.payload, "active") && conflicts.is_empty(),
            "conflicts": conflicts,
        }));
    }
    if query.resource_id.is_some() {
        let single = items.into_iter().next().unwrap_or_else(|| json!({}));
        Ok(ok(&request_id.0, single))
    } else {
        Ok(ok(&request_id.0, json!({ "items": items })))
    }
}

// ---------------------------------------------------------------------------
// Holds (#54) + waitlist notification on release (#69)
// ---------------------------------------------------------------------------

fn hold_view(hold: &MarketplaceEntity) -> Value {
    let mut view = entity_view(hold);
    let remaining = parse_datetime(s(&hold.payload, "expiresAt"))
        .map_or(0, |expires| (expires - Utc::now()).num_seconds().max(0));
    set(&mut view, "remainingSeconds", json!(remaining));
    view
}

fn hold_accessible(principal: &Principal, hold: &MarketplaceEntity) -> bool {
    uuid_of(&hold.payload, "coupleUserId") == Some(principal.user_id)
        || uuid_of(&hold.payload, "createdBy") == Some(principal.user_id)
        || hold
            .scope_id
            .is_some_and(|org_id| principal.role_in_org(org_id).is_some())
        || is_admin(principal)
}

/// Notify the first matching waitlist couple that a slot freed (#69).
/// Matching: same organization, resource matches or waitlist is
/// resource-agnostic, desired interval overlaps the freed interval.
async fn notify_waitlist(
    state: &AppState,
    organization_id: Uuid,
    resource_id: Uuid,
    freed_start: DateTime<Utc>,
    freed_end: DateTime<Utc>,
) {
    let Ok(entries) = all(state, WAITLIST).await else {
        return;
    };
    let mut waiting: Vec<_> = entries
        .into_iter()
        .filter(|entry| {
            entry.scope_id == Some(organization_id)
                && s(&entry.payload, "status") == Some("waiting")
                && uuid_of(&entry.payload, "resourceId").is_none_or(|wanted| wanted == resource_id)
        })
        .filter(|entry| {
            match (
                parse_datetime(s(&entry.payload, "desiredStartsAt")),
                parse_datetime(s(&entry.payload, "desiredEndsAt")),
            ) {
                (Some(start), Some(end)) => overlaps(start, end, freed_start, freed_end),
                _ => false,
            }
        })
        .collect();
    waiting.sort_by_key(|entry| entry.created_at);
    if let Some(mut entry) = waiting.into_iter().next() {
        set(&mut entry.payload, "status", json!("notified"));
        set(&mut entry.payload, "notifiedAt", json!(Utc::now()));
        let couple_user_id = uuid_of(&entry.payload, "coupleUserId");
        let _ = save_entity(state, &entry).await;
        if let Some(couple_user_id) = couple_user_id {
            notify_user(
                state,
                couple_user_id,
                Some(organization_id),
                "waitlist_slot_free",
                "Lịch bạn đang chờ vừa trống. Hãy giữ lịch sớm trước khi người khác đặt.",
            )
            .await;
        }
    }
}

/// Release every active reservation matching a predicate, notifying the
/// waitlist per freed resource. Returns released reservation ids.
async fn release_reservations_where<F>(state: &AppState, predicate: F) -> ApiResult<Vec<Uuid>>
where
    F: Fn(&MarketplaceEntity) -> bool,
{
    let mut released = Vec::new();
    for reservation in all(state, RESERVATIONS).await? {
        if s(&reservation.payload, "status") != Some("active") || !predicate(&reservation) {
            continue;
        }
        state.store.release_reservation(reservation.id).await?;
        released.push(reservation.id);
        if let (Some(org_id), Some(resource_id), Some(start), Some(end)) = (
            reservation.scope_id,
            uuid_of(&reservation.payload, "resourceId"),
            parse_datetime(s(&reservation.payload, "rawStartsAt"))
                .or_else(|| parse_datetime(s(&reservation.payload, "startsAt"))),
            parse_datetime(s(&reservation.payload, "rawEndsAt"))
                .or_else(|| parse_datetime(s(&reservation.payload, "endsAt"))),
        ) {
            notify_waitlist(state, org_id, resource_id, start, end).await;
        }
    }
    Ok(released)
}

/// Lazily expire active holds past their deadline: status expired,
/// reservation released, both sides notified, waitlist informed (#54).
async fn expire_holds(state: &AppState, organization_id: Option<Uuid>) -> ApiResult<()> {
    let now = Utc::now();
    for mut hold in all(state, HOLDS).await? {
        if s(&hold.payload, "status") != Some("active") {
            continue;
        }
        if organization_id.is_some() && hold.scope_id != organization_id {
            continue;
        }
        let Some(expires_at) = parse_datetime(s(&hold.payload, "expiresAt")) else {
            continue;
        };
        if expires_at > now {
            continue;
        }
        set(&mut hold.payload, "status", json!("expired"));
        let hold = save_entity(state, &hold).await?;
        let hold_id = hold.id;
        release_reservations_where(state, |reservation| {
            uuid_of(&reservation.payload, "holdId") == Some(hold_id)
                && uuid_of(&reservation.payload, "bookingId").is_none()
        })
        .await?;
        let detail = "Lịch giữ tạm đã hết hạn và được giải phóng tự động.";
        if let Some(couple_user_id) = uuid_of(&hold.payload, "coupleUserId") {
            notify_user(state, couple_user_id, hold.scope_id, "hold_expired", detail).await;
        }
        if let Some(org_id) = hold.scope_id {
            notify_org_managers(state, org_id, "hold_expired", detail).await;
        }
    }
    Ok(())
}

/// Proactive hold-expiring reminders (hardening): warn both sides
/// before a hold lapses instead of only notifying after expiry.
/// Two thresholds — 6h and 1h before `expiresAt` — each deduped by a
/// marker on the hold payload (`holdExpiringRemindedAt` /
/// `holdExpiringUrgentRemindedAt`), cleared when the hold is extended.
/// Returns how many reminders were sent. Notifications go through the
/// normal outbox, so preferences + push apply.
pub async fn run_hold_expiring_reminders(state: &AppState, now: DateTime<Utc>) -> ApiResult<usize> {
    // Expire first so reminders never fire for already-dead holds.
    expire_holds(state, None).await?;
    let mut sent = 0_usize;
    for mut hold in all(state, HOLDS).await? {
        if s(&hold.payload, "status") != Some("active") {
            continue;
        }
        let Some(expires_at) = parse_datetime(s(&hold.payload, "expiresAt")) else {
            continue;
        };
        let remaining = expires_at - now;
        if remaining <= Duration::zero() {
            continue;
        }
        let (marker, label) = if remaining <= Duration::hours(1) {
            ("holdExpiringUrgentRemindedAt", "1 giờ")
        } else if remaining <= Duration::hours(6) {
            ("holdExpiringRemindedAt", "6 giờ")
        } else {
            continue;
        };
        if s(&hold.payload, marker).is_some() {
            continue;
        }
        set(&mut hold.payload, marker, json!(now));
        let hold = save_entity(state, &hold).await?;
        let detail = format!(
            "Lịch giữ tạm sẽ hết hạn trong vòng {label} (lúc {}). Hãy xác nhận đặt cọc hoặc gia hạn để giữ lịch.",
            expires_at.format("%d/%m/%Y %H:%M UTC")
        );
        if let Some(couple_user_id) = uuid_of(&hold.payload, "coupleUserId") {
            notify_user(
                state,
                couple_user_id,
                hold.scope_id,
                "hold_expiring",
                &detail,
            )
            .await;
        }
        if let Some(org_id) = hold.scope_id {
            notify_org_managers(state, org_id, "hold_expiring", &detail).await;
        }
        sent += 1;
    }
    Ok(sent)
}

/// Background worker scanning for expiring holds every 5 minutes
/// (same shape as the planning reminder worker).
pub fn spawn_hold_reminder_worker(state: AppState) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(300));
        loop {
            ticker.tick().await;
            match run_hold_expiring_reminders(&state, Utc::now()).await {
                Ok(sent) if sent > 0 => {
                    tracing::info!(sent, "hold-expiring reminders sent");
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(%error, "hold-expiring reminder run failed");
                }
            }
        }
    });
}

/// Create one reservation atomically; Ok(None) on overlap conflict.
async fn reserve_resource(
    state: &AppState,
    organization_id: Uuid,
    resource: &MarketplaceEntity,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    hold_id: Option<Uuid>,
    booking_id: Option<Uuid>,
) -> ApiResult<Option<Uuid>> {
    let buffered_start = start - Duration::minutes(i(&resource.payload, "bufferBeforeMinutes"));
    let buffered_end = end + Duration::minutes(i(&resource.payload, "bufferAfterMinutes"));
    let reservation_id = Uuid::new_v4();
    let now = Utc::now();
    let entity = MarketplaceEntity {
        kind: RESERVATIONS.to_owned(),
        id: reservation_id,
        scope_id: Some(organization_id),
        payload: json!({
            "organizationId": organization_id,
            "resourceId": resource.id,
            "startsAt": buffered_start,
            "endsAt": buffered_end,
            "rawStartsAt": start,
            "rawEndsAt": end,
            "status": "active",
            "holdId": hold_id,
            "bookingId": booking_id,
        }),
        created_at: now,
        updated_at: now,
    };
    let created = state
        .store
        .create_reservation_if_free(entity, resource.id, buffered_start, buffered_end)
        .await?;
    Ok(created.then_some(reservation_id))
}

async fn create_hold(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(
        &body,
        &["organizationId", "resourceId", "startsAt", "endsAt"],
    )?;
    let organization_id = uuid_of(&body, "organizationId").ok_or_else(ApiError::not_found)?;
    let resource_id = uuid_of(&body, "resourceId").ok_or_else(ApiError::not_found)?;
    require_org_exists(&state, organization_id).await?;
    expire_holds(&state, Some(organization_id)).await?;
    let (starts_at, ends_at) = require_interval(&body, "startsAt", "endsAt")?;
    let vendor_side = principal.role_in_org(organization_id).is_some();
    let wedding_project_id = uuid_of(&body, "weddingProjectId");
    if !vendor_side {
        // A couple holding for a project must be its editor; without a
        // project the hold belongs to the caller personally.
        if let Some(project_id) = wedding_project_id {
            require_project_editor(&state, project_id, principal.user_id).await?;
        }
    }
    let resource = get_scoped(&state, RESOURCES, organization_id, resource_id).await?;
    if !b(&resource.payload, "active") {
        return Err(resource_unavailable(&[json!({
            "type": "inactive_resource",
            "startsAt": starts_at,
            "endsAt": ends_at,
        })]));
    }
    // Blackout / working-hours are checked before the atomic reserve;
    // reservation overlap is decided inside create_reservation_if_free
    // so concurrent holds cannot both win (#55).
    let conflicts =
        resource_conflicts(&state, organization_id, &resource, starts_at, ends_at, None).await?;
    let blocking: Vec<Value> = conflicts
        .into_iter()
        .filter(|conflict| s(conflict, "type") != Some("reservation"))
        .collect();
    if !blocking.is_empty() {
        return Err(resource_unavailable(&blocking));
    }
    let policy = policy_of(&state, organization_id).await?;
    let expires_at = Utc::now() + hold_duration(&policy);
    let hold_id = Uuid::new_v4();
    let reservation_id = reserve_resource(
        &state,
        organization_id,
        &resource,
        starts_at,
        ends_at,
        Some(hold_id),
        None,
    )
    .await?;
    let Some(reservation_id) = reservation_id else {
        return Err(resource_unavailable(&[json!({
            "type": "reservation",
            "startsAt": starts_at,
            "endsAt": ends_at,
        })]));
    };
    let couple_user_id = if vendor_side {
        uuid_of(&body, "coupleUserId").unwrap_or(principal.user_id)
    } else {
        principal.user_id
    };
    let hold = create_entity_with_id(
        &state,
        HOLDS,
        hold_id,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "resourceId": resource_id,
            "resourceName": s(&resource.payload, "name").unwrap_or_default(),
            "startsAt": starts_at,
            "endsAt": ends_at,
            "expiresAt": expires_at,
            "status": "active",
            "extensions": 0,
            "weddingProjectId": wedding_project_id,
            "coupleUserId": couple_user_id,
            "createdBy": principal.user_id,
            "reservationId": reservation_id,
            "note": s(&body, "note").unwrap_or_default(),
        }),
    )
    .await?;
    let detail = format!(
        "Lịch {} đã được giữ tạm tới {}.",
        s(&resource.payload, "name").unwrap_or_default(),
        expires_at.format("%d/%m/%Y %H:%M UTC")
    );
    notify_user(
        &state,
        couple_user_id,
        Some(organization_id),
        "hold_created",
        &detail,
    )
    .await;
    notify_org_managers(&state, organization_id, "hold_created", &detail).await;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "hold.create",
        "hold",
        hold.id,
        json!({ "resourceId": resource_id }),
    )
    .await;
    Ok(created(&request_id.0, hold_view(&hold)))
}

async fn load_hold(
    state: &AppState,
    principal: &Principal,
    hold_id: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let hold = get_entity(state, HOLDS, hold_id).await?;
    expire_holds(state, hold.scope_id).await?;
    let hold = get_entity(state, HOLDS, hold_id).await?;
    if hold_accessible(principal, &hold) {
        Ok(hold)
    } else {
        Err(ApiError::not_found())
    }
}

async fn get_hold(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(hold_id): Path<Uuid>,
) -> ApiResult<Response> {
    let hold = load_hold(&state, &principal, hold_id).await?;
    Ok(ok(&request_id.0, hold_view(&hold)))
}

async fn extend_hold(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(hold_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let mut hold = load_hold(&state, &principal, hold_id).await?;
    let organization_id = org_of(&hold)?;
    let couple_side = uuid_of(&hold.payload, "coupleUserId") == Some(principal.user_id);
    if !couple_side {
        require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    }
    if s(&hold.payload, "status") != Some("active") {
        return Err(ApiError::conflict(
            "HOLD_NOT_ACTIVE",
            "Lịch giữ tạm không còn hiệu lực để gia hạn.",
        ));
    }
    let policy = policy_of(&state, organization_id).await?;
    let extensions = i(&hold.payload, "extensions");
    if extensions >= i(&policy, "holdExtendMax") {
        return Err(ApiError::conflict(
            "HOLD_EXTEND_LIMIT",
            "Lịch giữ tạm đã hết số lần gia hạn theo chính sách.",
        ));
    }
    // Re-check blackout / working hours; the reservation itself is
    // unchanged, so no other party can have taken the slot meanwhile.
    let resource_id = uuid_of(&hold.payload, "resourceId").ok_or_else(ApiError::not_found)?;
    let resource = get_scoped(&state, RESOURCES, organization_id, resource_id).await?;
    let starts_at = require_datetime(&hold.payload, "startsAt")?;
    let ends_at = require_datetime(&hold.payload, "endsAt")?;
    let blocking: Vec<Value> =
        resource_conflicts(&state, organization_id, &resource, starts_at, ends_at, None)
            .await?
            .into_iter()
            .filter(|conflict| s(conflict, "type") != Some("reservation"))
            .collect();
    if !blocking.is_empty() {
        return Err(resource_unavailable(&blocking));
    }
    let current_expiry = parse_datetime(s(&hold.payload, "expiresAt")).unwrap_or_else(Utc::now);
    let new_expiry = current_expiry.max(Utc::now()) + hold_duration(&policy);
    set(&mut hold.payload, "expiresAt", json!(new_expiry));
    set(&mut hold.payload, "extensions", json!(extensions + 1));
    // New deadline earns fresh expiring reminders.
    if let Some(object) = hold.payload.as_object_mut() {
        object.remove("holdExpiringRemindedAt");
        object.remove("holdExpiringUrgentRemindedAt");
    }
    let hold = save_entity(&state, &hold).await?;
    Ok(ok(&request_id.0, hold_view(&hold)))
}

async fn delete_hold(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(hold_id): Path<Uuid>,
) -> ApiResult<Response> {
    let mut hold = load_hold(&state, &principal, hold_id).await?;
    let organization_id = org_of(&hold)?;
    let couple_side = uuid_of(&hold.payload, "coupleUserId") == Some(principal.user_id)
        || uuid_of(&hold.payload, "createdBy") == Some(principal.user_id);
    if !couple_side {
        require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    }
    if s(&hold.payload, "status") == Some("active") {
        set(&mut hold.payload, "status", json!("released"));
        hold = save_entity(&state, &hold).await?;
        release_reservations_where(&state, |reservation| {
            uuid_of(&reservation.payload, "holdId") == Some(hold_id)
                && uuid_of(&reservation.payload, "bookingId").is_none()
        })
        .await?;
        audit_booking(
            &state,
            Some(organization_id),
            principal.user_id,
            "hold.release",
            "hold",
            hold_id,
            json!({}),
        )
        .await;
    }
    Ok(ok(&request_id.0, hold_view(&hold)))
}

// ---------------------------------------------------------------------------
// Quotes: approve/reject/versions (#58) + vendor tracking wiring (#33)
// ---------------------------------------------------------------------------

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
        "excludes": payload.get("excludes").cloned().unwrap_or_else(|| json!([])),
        "approvedAt": payload.get("approvedAt").cloned().unwrap_or(Value::Null),
        "rejectedAt": payload.get("rejectedAt").cloned().unwrap_or(Value::Null),
        "createdAt": quote.created_at,
    })
}

async fn quote_request_of(
    state: &AppState,
    quote: &MarketplaceEntity,
) -> ApiResult<MarketplaceEntity> {
    let request_id = uuid_of(&quote.payload, "requestId").ok_or_else(ApiError::not_found)?;
    get_entity(state, QUOTE_REQUESTS, request_id).await
}

fn quote_party(
    principal: &Principal,
    quote: &MarketplaceEntity,
    request: &MarketplaceEntity,
) -> Option<Party> {
    if uuid_of(&request.payload, "coupleUserId") == Some(principal.user_id) {
        Some(Party::Couple)
    } else if quote
        .scope_id
        .is_some_and(|org_id| principal.role_in_org(org_id).is_some())
    {
        Some(Party::Vendor)
    } else if is_admin(principal) {
        Some(Party::Admin)
    } else {
        None
    }
}

async fn load_quote_party(
    state: &AppState,
    principal: &Principal,
    quote_id: Uuid,
) -> ApiResult<(MarketplaceEntity, MarketplaceEntity, Party)> {
    let quote = get_entity(state, VENDOR_QUOTES, quote_id).await?;
    let request = quote_request_of(state, &quote).await?;
    match quote_party(principal, &quote, &request) {
        Some(party) => Ok((quote, request, party)),
        None => Err(ApiError::not_found()),
    }
}

fn tracking_rank(status: &str) -> i64 {
    match status {
        "shortlisted" => 1,
        "quoted" => 2,
        "booked" => 3,
        "done" => 4,
        _ => 0,
    }
}

/// Sync the couple's vendor-tracking row (#33) with quote/booking
/// reality: find by organizationId (or vendor name for rows created
/// manually in planning), create when missing, only ever advance the
/// status todo -> shortlisted -> quoted -> booked -> done. The
/// organizationId/quoteId/bookingId links are written directly via the
/// store because planning's merge fields do not include them.
#[expect(
    clippy::too_many_arguments,
    reason = "aggregate helper mirrors the stored payload fields"
)]
async fn sync_vendor_tracking(
    state: &AppState,
    project_id: Option<Uuid>,
    organization_id: Uuid,
    vendor_name: &str,
    category: &str,
    status: &str,
    quote_id: Option<Uuid>,
    booking_id: Option<Uuid>,
) {
    let Some(project_id) = project_id else {
        return;
    };
    let Ok(trackings) = state
        .store
        .planning_entities("vendor_trackings", project_id)
        .await
    else {
        return;
    };
    let existing = trackings.into_iter().find(|tracking| {
        !b(&tracking.payload, "deleted")
            && (uuid_of(&tracking.payload, "organizationId") == Some(organization_id)
                || (uuid_of(&tracking.payload, "organizationId").is_none()
                    && !vendor_name.is_empty()
                    && s(&tracking.payload, "vendorName") == Some(vendor_name))
                || (booking_id.is_some() && uuid_of(&tracking.payload, "bookingId") == booking_id))
    });
    let now = Utc::now();
    let entity = match existing {
        Some(mut tracking) => {
            let current = s(&tracking.payload, "status").unwrap_or("todo").to_owned();
            if tracking_rank(status) >= tracking_rank(&current) {
                set(&mut tracking.payload, "status", json!(status));
            }
            set(
                &mut tracking.payload,
                "organizationId",
                json!(organization_id),
            );
            if quote_id.is_some() {
                set(&mut tracking.payload, "quoteId", json!(quote_id));
            }
            if booking_id.is_some() {
                set(&mut tracking.payload, "bookingId", json!(booking_id));
            }
            if s(&tracking.payload, "vendorName")
                .unwrap_or_default()
                .is_empty()
            {
                set(&mut tracking.payload, "vendorName", json!(vendor_name));
            }
            tracking.updated_at = now;
            tracking
        }
        None => PlanningEntity {
            kind: "vendor_trackings".to_owned(),
            id: Uuid::new_v4(),
            project_id,
            payload: json!({
                "categoryCode": category,
                "categoryName": if category.is_empty() { vendor_name } else { category },
                "vendorName": vendor_name,
                "status": status,
                "contactName": "",
                "phone": "",
                "notes": "",
                "budgetItemId": null,
                "organizationId": organization_id,
                "quoteId": quote_id,
                "bookingId": booking_id,
            }),
            created_at: now,
            updated_at: now,
        },
    };
    let _ = state.store.put_planning_entity(entity).await;
}

async fn get_quote(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (quote, _request, _party) = load_quote_party(&state, &principal, quote_id).await?;
    Ok(ok(&request_id.0, quote_view(&quote)))
}

async fn list_org_quotes(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let items: Vec<Value> = all(&state, VENDOR_QUOTES)
        .await?
        .iter()
        .filter(|quote| quote.scope_id == Some(organization_id))
        .map(quote_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn approve_quote(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (mut quote, request, party) = load_quote_party(&state, &principal, quote_id).await?;
    if party != Party::Couple {
        return Err(ApiError::not_found());
    }
    match s(&quote.payload, "status").unwrap_or("active") {
        "approved" => return Ok(ok(&request_id.0, quote_view(&quote))),
        "active" => {}
        _ => {
            return Err(ApiError::conflict(
                "QUOTE_NOT_ACTIVE",
                "Báo giá này không còn hiệu lực để duyệt.",
            ))
        }
    }
    set(&mut quote.payload, "status", json!("approved"));
    set(&mut quote.payload, "approvedAt", json!(Utc::now()));
    set(&mut quote.payload, "approvedBy", json!(principal.user_id));
    let quote = save_entity(&state, &quote).await?;
    // Approving one quote supersedes the request's other live quotes.
    for mut other in all(&state, VENDOR_QUOTES).await? {
        if other.id != quote.id
            && uuid_of(&other.payload, "requestId") == Some(request.id)
            && s(&other.payload, "status") == Some("active")
        {
            set(&mut other.payload, "status", json!("superseded"));
            save_entity(&state, &other).await?;
        }
    }
    let organization_id = org_of(&quote)?;
    sync_vendor_tracking(
        &state,
        request.scope_id,
        organization_id,
        s(&quote.payload, "vendorName").unwrap_or_default(),
        s(&request.payload, "category").unwrap_or_default(),
        "quoted",
        Some(quote.id),
        None,
    )
    .await;
    notify_org_managers(
        &state,
        organization_id,
        "booking_created",
        "Cặp đôi đã duyệt báo giá của bạn. Hãy chuẩn bị hợp đồng và lịch đặt cọc.",
    )
    .await;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_quote.approve",
        "vendor_quote",
        quote.id,
        json!({ "totalVnd": i(&quote.payload, "totalVnd") }),
    )
    .await;
    Ok(ok(&request_id.0, quote_view(&quote)))
}

async fn reject_quote(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_id): Path<Uuid>,
    body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (mut quote, _request, party) = load_quote_party(&state, &principal, quote_id).await?;
    if party != Party::Couple {
        return Err(ApiError::not_found());
    }
    if s(&quote.payload, "status") == Some("approved") {
        return Err(ApiError::conflict(
            "QUOTE_ALREADY_APPROVED",
            "Báo giá đã được duyệt, không thể từ chối.",
        ));
    }
    let reason = body
        .as_ref()
        .and_then(|Json(body)| s(body, "reason").map(str::to_owned))
        .unwrap_or_default();
    set(&mut quote.payload, "status", json!("rejected"));
    set(&mut quote.payload, "rejectedAt", json!(Utc::now()));
    set(&mut quote.payload, "rejectReason", json!(reason));
    let quote = save_entity(&state, &quote).await?;
    Ok(ok(&request_id.0, quote_view(&quote)))
}

async fn send_quote(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (mut quote, request, _party) = load_quote_party(&state, &principal, quote_id).await?;
    let organization_id = org_of(&quote)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    set(&mut quote.payload, "sentAt", json!(Utc::now()));
    let quote = save_entity(&state, &quote).await?;
    if let Some(couple_user_id) = uuid_of(&request.payload, "coupleUserId") {
        let vendor_name = s(&quote.payload, "vendorName")
            .unwrap_or_default()
            .to_owned();
        let _ = notifications::notify(
            &state,
            couple_user_id,
            Some(organization_id),
            "quote_received",
            &[("vendorName", &vendor_name)],
        )
        .await;
    }
    Ok(ok(&request_id.0, quote_view(&quote)))
}

/// Recompute quote totals from line items with marketplace VAT
/// semantics: vatIncluded=true keeps total = subtotal.
fn quote_totals(body: &Value, fallback: &Value) -> ApiResult<(Vec<Value>, i64, i64, i64)> {
    let raw_items = if arr(body, "lineItems").is_empty() {
        arr(fallback, "lineItems").to_vec()
    } else {
        arr(body, "lineItems").to_vec()
    };
    if raw_items.is_empty() {
        return Err(ApiError::validation(
            "lineItems",
            "REQUIRED",
            "Báo giá cần ít nhất một hạng mục.",
        ));
    }
    let mut line_items = Vec::new();
    let mut subtotal: i64 = 0;
    for item in &raw_items {
        let label = s(item, "label")
            .or_else(|| s(item, "name"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        let quantity = item.get("quantity").and_then(Value::as_f64).unwrap_or(1.0);
        let unit_price = i(item, "unitPriceVnd");
        if label.is_empty() || quantity <= 0.0 || unit_price < 0 {
            return Err(ApiError::validation(
                "lineItems",
                "INVALID_VALUE",
                "Mỗi hạng mục cần tên, số lượng dương và đơn giá không âm.",
            ));
        }
        let unit: f64 = unit_price.to_string().parse().unwrap_or(0.0);
        let amount = money_from_float(quantity * unit);
        subtotal += amount;
        line_items.push(json!({
            "label": label,
            "quantity": item.get("quantity").cloned().unwrap_or(json!(1)),
            "unitPriceVnd": unit_price,
            "amountVnd": amount,
        }));
    }
    let vat_included = if body.get("vatIncluded").is_some() {
        b(body, "vatIncluded")
    } else {
        b(fallback, "vatIncluded")
    };
    let vat_rate = body
        .get("vatRatePercent")
        .and_then(Value::as_f64)
        .or_else(|| fallback.get("vatRatePercent").and_then(Value::as_f64))
        .unwrap_or(8.0);
    if !(0.0..=100.0).contains(&vat_rate) {
        return Err(ApiError::validation(
            "vatRatePercent",
            "INVALID_VALUE",
            "Thuế suất VAT phải từ 0 đến 100%.",
        ));
    }
    let subtotal_f: f64 = subtotal.to_string().parse().unwrap_or(0.0);
    let vat_amount = if vat_included {
        money_from_float(subtotal_f * vat_rate / (100.0 + vat_rate))
    } else {
        money_from_float(subtotal_f * vat_rate / 100.0)
    };
    let total = if vat_included {
        subtotal
    } else {
        subtotal + vat_amount
    };
    Ok((line_items, subtotal, vat_amount, total))
}

async fn create_quote_version(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (quote, request, _party) = load_quote_party(&state, &principal, quote_id).await?;
    let organization_id = org_of(&quote)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    if s(&quote.payload, "status") == Some("approved") {
        return Err(ApiError::conflict(
            "QUOTE_ALREADY_APPROVED",
            "Báo giá đã duyệt không sửa trực tiếp; hãy tạo phụ lục hợp đồng hoặc báo giá mới.",
        ));
    }
    let lead_id = uuid_of(&quote.payload, "leadId");
    let siblings: Vec<_> = all(&state, VENDOR_QUOTES)
        .await?
        .into_iter()
        .filter(|sibling| uuid_of(&sibling.payload, "leadId") == lead_id)
        .collect();
    let version = siblings
        .iter()
        .map(|sibling| i(&sibling.payload, "version"))
        .max()
        .unwrap_or(0)
        + 1;
    let (line_items, subtotal, vat_amount, total) = quote_totals(&body, &quote.payload)?;
    let vat_included = if body.get("vatIncluded").is_some() {
        b(&body, "vatIncluded")
    } else {
        b(&quote.payload, "vatIncluded")
    };
    let vat_rate = body.get("vatRatePercent").cloned().unwrap_or_else(|| {
        quote
            .payload
            .get("vatRatePercent")
            .cloned()
            .unwrap_or(json!(8))
    });
    for mut sibling in siblings {
        if s(&sibling.payload, "status") == Some("active") {
            set(&mut sibling.payload, "status", json!("superseded"));
            save_entity(&state, &sibling).await?;
        }
    }
    let new_quote = create_entity(
        &state,
        VENDOR_QUOTES,
        Some(organization_id),
        json!({
            "leadId": lead_id,
            "requestId": request.id,
            "organizationId": organization_id,
            "vendorName": s(&quote.payload, "vendorName").unwrap_or_default(),
            "version": version,
            "status": "active",
            "validUntil": body.get("validUntil").cloned()
                .unwrap_or_else(|| quote.payload.get("validUntil").cloned().unwrap_or(Value::Null)),
            "lineItems": line_items,
            "subtotalVnd": subtotal,
            "vatIncluded": vat_included,
            "vatRatePercent": vat_rate,
            "vatAmountVnd": vat_amount,
            "totalVnd": total,
            "terms": s(&body, "terms").unwrap_or_else(|| s(&quote.payload, "terms").unwrap_or_default()),
            "excludes": body.get("excludes").cloned()
                .unwrap_or_else(|| quote.payload.get("excludes").cloned().unwrap_or_else(|| json!([]))),
            "previousVersionId": quote.id,
        }),
    )
    .await?;
    if let Some(couple_user_id) = uuid_of(&request.payload, "coupleUserId") {
        let vendor_name = s(&new_quote.payload, "vendorName")
            .unwrap_or_default()
            .to_owned();
        let _ = notifications::notify(
            &state,
            couple_user_id,
            Some(organization_id),
            "quote_received",
            &[("vendorName", &vendor_name)],
        )
        .await;
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "vendor_quote.version",
        "vendor_quote",
        new_quote.id,
        json!({ "version": version, "totalVnd": total }),
    )
    .await;
    Ok(created(&request_id.0, quote_view(&new_quote)))
}

async fn list_quote_versions(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(quote_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (quote, _request, _party) = load_quote_party(&state, &principal, quote_id).await?;
    let lead_id = uuid_of(&quote.payload, "leadId");
    let mut versions: Vec<_> = all(&state, VENDOR_QUOTES)
        .await?
        .into_iter()
        .filter(|sibling| uuid_of(&sibling.payload, "leadId") == lead_id)
        .collect();
    versions.sort_by_key(|sibling| i(&sibling.payload, "version"));
    let items: Vec<Value> = versions.iter().map(quote_view).collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

// ---------------------------------------------------------------------------
// Ledger + receivables + commission helpers
// ---------------------------------------------------------------------------

async fn record_ledger(
    state: &AppState,
    organization_id: Uuid,
    booking_id: Option<Uuid>,
    entry_type: &str,
    amount_vnd: i64,
    ref_id: Option<Uuid>,
    note: &str,
) -> ApiResult<MarketplaceEntity> {
    create_entity(
        state,
        LEDGER,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking_id,
            "type": entry_type,
            "amountVnd": amount_vnd,
            "refId": ref_id,
            "note": note,
        }),
    )
    .await
}

fn reconciliation_code() -> String {
    // Short, no diacritics, bank-transfer-content friendly: WH + 8 hex.
    let raw = Uuid::new_v4().simple().to_string();
    format!("WH{}", raw[..8].to_uppercase())
}

async fn unique_reconciliation_code(state: &AppState) -> ApiResult<String> {
    let existing: Vec<String> = all(state, RECEIVABLES)
        .await?
        .iter()
        .filter_map(|entity| s(&entity.payload, "reconciliationCode").map(str::to_owned))
        .collect();
    loop {
        let code = reconciliation_code();
        if !existing.contains(&code) {
            return Ok(code);
        }
    }
}

async fn create_receivable(
    state: &AppState,
    organization_id: Uuid,
    booking: &MarketplaceEntity,
    kind: &str,
    amount_vnd: i64,
    due_at: DateTime<Utc>,
    label: &str,
) -> ApiResult<MarketplaceEntity> {
    let code = unique_reconciliation_code(state).await?;
    create_entity(
        state,
        RECEIVABLES,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "weddingProjectId": booking.payload.get("weddingProjectId").cloned().unwrap_or(Value::Null),
            "coupleUserId": booking.payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
            "kind": kind,
            "label": label,
            "amountVnd": amount_vnd,
            "paidVnd": 0,
            "status": "pending",
            "dueAt": due_at,
            "reconciliationCode": code,
            "payments": [],
        }),
    )
    .await
}

fn receivable_view(receivable: &MarketplaceEntity) -> Value {
    let mut view = entity_view(receivable);
    let remaining =
        (i(&receivable.payload, "amountVnd") - i(&receivable.payload, "paidVnd")).max(0);
    set(&mut view, "remainingVnd", json!(remaining));
    let overdue = matches!(
        s(&receivable.payload, "status"),
        Some("pending" | "partially_paid" | "overdue")
    ) && parse_datetime(s(&receivable.payload, "dueAt"))
        .is_some_and(|due| due < Utc::now());
    set(&mut view, "isOverdue", json!(overdue));
    view
}

async fn receivables_of_booking(
    state: &AppState,
    booking_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    let mut items: Vec<_> = all(state, RECEIVABLES)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking_id))
        .collect();
    items
        .sort_by_key(|entity| parse_datetime(s(&entity.payload, "dueAt")).unwrap_or_else(Utc::now));
    Ok(items)
}

/// (paid excluding security deposit, security deposit paid)
fn paid_totals(receivables: &[MarketplaceEntity]) -> (i64, i64) {
    let mut paid = 0;
    let mut security = 0;
    for receivable in receivables {
        if s(&receivable.payload, "kind") == Some("security_deposit") {
            security += i(&receivable.payload, "paidVnd");
        } else {
            paid += i(&receivable.payload, "paidVnd");
        }
    }
    (paid, security)
}

fn append_history(booking: &mut MarketplaceEntity, status: &str, actor: Uuid, reason: &str) {
    let mut history = arr(&booking.payload, "history").to_vec();
    history.push(json!({
        "status": status,
        "at": Utc::now(),
        "actorUserId": actor,
        "reason": reason,
    }));
    set(&mut booking.payload, "history", json!(history));
}

/// Accrue platform commission once per booking, on completion (#67).
/// Assumed commission percent comes from the booking's policy snapshot;
/// a platform-funded coupon discount is deducted from the commission,
/// a shared one half. Partner split is recorded, not paid here.
async fn accrue_commission(state: &AppState, booking: &MarketplaceEntity) -> ApiResult<()> {
    let organization_id = org_of(booking)?;
    let existing = all(state, COMMISSIONS).await?.into_iter().any(|entity| {
        uuid_of(&entity.payload, "bookingId") == Some(booking.id)
            && s(&entity.payload, "type") == Some("platform_commission")
    });
    if existing {
        return Ok(());
    }
    let policy = booking
        .payload
        .get("policySnapshot")
        .cloned()
        .unwrap_or_else(|| default_policy(organization_id));
    let total = i(&booking.payload, "totalVnd");
    let commission_percent = f(&policy, "commissionPercent");
    let mut amount = percent_of(total, commission_percent);
    let discount = i(&booking.payload, "discountVnd");
    match s(&booking.payload, "couponCostBearer") {
        Some("platform") => amount = (amount - discount).max(0),
        Some("shared") => amount = (amount - discount / 2).max(0),
        _ => {}
    }
    let partner_percent = f(&policy, "partnerPercent");
    let partner_amount = percent_of(amount, partner_percent);
    let period = Utc::now().format("%Y-%m").to_string();
    let commission = create_entity(
        state,
        COMMISSIONS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "type": "platform_commission",
            "status": "accrued",
            "period": period,
            "grossVnd": total,
            "commissionPercent": commission_percent,
            "amountVnd": amount,
            "partnerPercent": partner_percent,
            "partnerAmountVnd": partner_amount,
            "referralCode": booking.payload.get("referralCode").cloned().unwrap_or(Value::Null),
            "couponCostBearer": booking.payload.get("couponCostBearer").cloned().unwrap_or(Value::Null),
            "direction": "vendor_pays_platform",
            "note": "Hoa hồng nền tảng ghi nhận khi booking hoàn thành; nền tảng không giữ tiền của cặp đôi.",
        }),
    )
    .await?;
    record_ledger(
        state,
        organization_id,
        Some(booking.id),
        "commission_accrued",
        -amount,
        Some(commission.id),
        "Ghi nhận hoa hồng nền tảng (giả định theo chính sách).",
    )
    .await?;
    Ok(())
}

/// Reverse accrued commission once when money is refunded / the
/// booking is cancelled after accrual (#67 clawback).
async fn clawback_commission(state: &AppState, booking: &MarketplaceEntity) -> ApiResult<()> {
    let organization_id = org_of(booking)?;
    let commissions = all(state, COMMISSIONS).await?;
    if commissions.iter().any(|entity| {
        uuid_of(&entity.payload, "bookingId") == Some(booking.id)
            && s(&entity.payload, "type") == Some("clawback")
    }) {
        return Ok(());
    }
    let Some(mut original) = commissions.into_iter().find(|entity| {
        uuid_of(&entity.payload, "bookingId") == Some(booking.id)
            && s(&entity.payload, "type") == Some("platform_commission")
            && s(&entity.payload, "status") == Some("accrued")
    }) else {
        return Ok(());
    };
    let amount = i(&original.payload, "amountVnd");
    set(&mut original.payload, "status", json!("clawed_back"));
    save_entity(state, &original).await?;
    let clawback = create_entity(
        state,
        COMMISSIONS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "type": "clawback",
            "status": "clawed_back",
            "period": Utc::now().format("%Y-%m").to_string(),
            "grossVnd": i(&original.payload, "grossVnd"),
            "commissionPercent": original.payload.get("commissionPercent").cloned().unwrap_or(Value::Null),
            "amountVnd": -amount,
            "partnerAmountVnd": -i(&original.payload, "partnerAmountVnd"),
            "referralCode": original.payload.get("referralCode").cloned().unwrap_or(Value::Null),
            "direction": "platform_reverses_commission",
            "note": "Đảo ngược hoa hồng do hủy/hoàn tiền.",
        }),
    )
    .await?;
    record_ledger(
        state,
        organization_id,
        Some(booking.id),
        "commission_clawback",
        amount,
        Some(clawback.id),
        "Đảo ngược hoa hồng do hủy/hoàn tiền.",
    )
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Bookings (#56, #57)
// ---------------------------------------------------------------------------

async fn booking_detail_view(state: &AppState, booking: &MarketplaceEntity) -> ApiResult<Value> {
    let mut view = entity_view(booking);
    let receivables = receivables_of_booking(state, booking.id).await?;
    let (paid, security_paid) = paid_totals(&receivables);
    let total = i(&booking.payload, "totalVnd");
    set(
        &mut view,
        "paymentSummary",
        json!({
            "totalVnd": total,
            "paidVnd": paid,
            "securityDepositPaidVnd": security_paid,
            "remainingVnd": (total - paid).max(0),
        }),
    );
    set(
        &mut view,
        "receivables",
        json!(receivables.iter().map(receivable_view).collect::<Vec<_>>()),
    );
    let mut contracts: Vec<_> = all(state, CONTRACTS)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking.id))
        .collect();
    contracts.sort_by_key(|entity| i(&entity.payload, "version"));
    set(
        &mut view,
        "contractSummary",
        contracts.last().map_or(Value::Null, |contract| {
            json!({
                "id": contract.id,
                "version": i(&contract.payload, "version"),
                "status": s(&contract.payload, "status").unwrap_or("draft"),
                "bodyHash": s(&contract.payload, "bodyHash").unwrap_or_default(),
            })
        }),
    );
    let disputes_count = all(state, DISPUTES)
        .await?
        .iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking.id))
        .count();
    set(&mut view, "disputesCount", json!(disputes_count));
    Ok(view)
}

/// Validate a coupon for booking creation (marketplace payload fields).
/// Returns (coupon, discountVnd). Invalid codes are a 422, never
/// silently ignored.
async fn coupon_discount(
    state: &AppState,
    organization_id: Uuid,
    code: &str,
    amount_vnd: i64,
    user_id: Uuid,
    event_start: DateTime<Utc>,
) -> ApiResult<(MarketplaceEntity, i64)> {
    let coupons = all(state, COUPONS).await?;
    let matches = |coupon: &MarketplaceEntity| {
        s(&coupon.payload, "code").is_some_and(|existing| existing.eq_ignore_ascii_case(code))
    };
    let coupon = coupons
        .iter()
        .find(|coupon| matches(coupon) && coupon.scope_id == Some(organization_id))
        .or_else(|| {
            coupons
                .iter()
                .find(|coupon| matches(coupon) && coupon.scope_id.is_none())
        })
        .cloned()
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "COUPON_INVALID",
                "Không tìm thấy mã giảm giá này cho nhà cung cấp đã chọn.",
            )
        })?;
    let payload = &coupon.payload;
    let invalid = |message: &str| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "COUPON_INVALID",
            message.to_owned(),
        )
    };
    if !b(payload, "active") {
        return Err(invalid("Mã giảm giá đã bị tắt."));
    }
    let today = Utc::now().date_naive();
    let parse_day = |key: &str| {
        s(payload, key)
            .and_then(|raw| NaiveDate::parse_from_str(&raw[..raw.len().min(10)], "%Y-%m-%d").ok())
    };
    if parse_day("validFrom").is_some_and(|from| today < from)
        || parse_day("validUntil").is_some_and(|until| today > until)
    {
        return Err(invalid("Mã giảm giá chưa đến hạn hoặc đã hết hạn."));
    }
    let event_day = event_start.date_naive();
    if parse_day("eventDateFrom").is_some_and(|from| event_day < from)
        || parse_day("eventDateTo").is_some_and(|to| event_day > to)
    {
        return Err(invalid("Ngày sự kiện nằm ngoài thời gian áp dụng của mã."));
    }
    if amount_vnd < i(payload, "minAmountVnd") {
        return Err(invalid("Giá trị đơn chưa đạt mức tối thiểu để dùng mã."));
    }
    if let Some(limit) = payload.get("usageLimit").and_then(Value::as_i64) {
        if limit > 0 && i(payload, "usedCount") >= limit {
            return Err(invalid("Mã giảm giá đã hết lượt sử dụng."));
        }
    }
    if let Some(limit) = payload.get("perUserLimit").and_then(Value::as_i64) {
        if limit > 0 {
            let used = all(state, COUPON_REDEMPTIONS)
                .await?
                .iter()
                .filter(|redemption| {
                    redemption.scope_id == Some(coupon.id)
                        && uuid_of(&redemption.payload, "userId") == Some(user_id)
                })
                .count();
            if i64::try_from(used).unwrap_or(i64::MAX) >= limit {
                return Err(invalid("Bạn đã dùng hết lượt của mã giảm giá này."));
            }
        }
    }
    let discount = if s(payload, "discountType").unwrap_or("percent") == "fixed" {
        i(payload, "discountValue")
    } else {
        percent_of(amount_vnd, f(payload, "discountValue"))
    };
    let discount = match payload.get("maxDiscountVnd").and_then(Value::as_i64) {
        Some(cap) if cap > 0 => discount.min(cap),
        _ => discount,
    };
    Ok((coupon, discount.clamp(0, amount_vnd.max(0))))
}

async fn create_booking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["quoteId", "startsAt", "endsAt"])?;
    let quote_id = uuid_of(&body, "quoteId").ok_or_else(ApiError::not_found)?;
    let (quote, request, party) = load_quote_party(&state, &principal, quote_id).await?;
    if party != Party::Couple {
        return Err(ApiError::not_found());
    }
    if s(&quote.payload, "status") != Some("approved") {
        return Err(ApiError::conflict(
            "QUOTE_NOT_APPROVED",
            "Chỉ tạo booking từ báo giá đã được cặp đôi duyệt.",
        ));
    }
    let organization_id = org_of(&quote)?;
    expire_holds(&state, Some(organization_id)).await?;
    let (starts_at, ends_at) = require_interval(&body, "startsAt", "endsAt")?;
    let project_id = uuid_of(&body, "weddingProjectId").or(request.scope_id);
    if let (Some(project_id), Some(request_project)) = (project_id, request.scope_id) {
        if project_id != request_project {
            return Err(ApiError::validation(
                "weddingProjectId",
                "INVALID_VALUE",
                "Hồ sơ cưới không khớp với yêu cầu báo giá.",
            ));
        }
    }
    if let Some(project_id) = project_id {
        require_project_editor(&state, project_id, principal.user_id).await?;
    }

    // Optional hold conversion: the hold must be live, same vendor and
    // belong to this couple.
    let hold = match uuid_of(&body, "holdId") {
        Some(hold_id) => {
            let hold = get_entity(&state, HOLDS, hold_id).await?;
            if hold.scope_id != Some(organization_id)
                || uuid_of(&hold.payload, "coupleUserId") != Some(principal.user_id)
                || s(&hold.payload, "status") != Some("active")
            {
                return Err(ApiError::conflict(
                    "HOLD_NOT_ACTIVE",
                    "Lịch giữ tạm không còn hiệu lực hoặc không thuộc về bạn.",
                ));
            }
            Some(hold)
        }
        None => None,
    };

    // Items default from the approved quote's line items (#56).
    let raw_items = if arr(&body, "items").is_empty() {
        arr(&quote.payload, "lineItems")
            .iter()
            .map(|item| {
                json!({
                    "name": s(item, "label").unwrap_or_default(),
                    "quantity": item.get("quantity").cloned().unwrap_or(json!(1)),
                    "unitPriceVnd": i(item, "unitPriceVnd"),
                })
            })
            .collect::<Vec<_>>()
    } else {
        arr(&body, "items").to_vec()
    };
    let mut items = Vec::new();
    for item in &raw_items {
        let name = s(item, "name")
            .or_else(|| s(item, "label"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        let quantity = item.get("quantity").and_then(Value::as_f64).unwrap_or(1.0);
        let unit_price = i(item, "unitPriceVnd");
        if name.is_empty() || quantity <= 0.0 || unit_price < 0 {
            return Err(ApiError::validation(
                "items",
                "INVALID_VALUE",
                "Mỗi hạng mục cần tên, số lượng dương và đơn giá không âm.",
            ));
        }
        let unit: f64 = unit_price.to_string().parse().unwrap_or(0.0);
        items.push(json!({
            "name": name,
            "quantity": item.get("quantity").cloned().unwrap_or(json!(1)),
            "unitPriceVnd": unit_price,
            "amountVnd": money_from_float(quantity * unit),
            "resourceId": item.get("resourceId").cloned().unwrap_or(Value::Null),
            "startsAt": item.get("startsAt").cloned().unwrap_or(Value::Null),
            "endsAt": item.get("endsAt").cloned().unwrap_or(Value::Null),
            "location": s(item, "location").unwrap_or_default(),
        }));
    }

    let gross_total = i(&quote.payload, "totalVnd");
    let (coupon, discount) = match s(&body, "couponCode").filter(|code| !code.trim().is_empty()) {
        Some(code) => {
            let (coupon, discount) = coupon_discount(
                &state,
                organization_id,
                code.trim(),
                gross_total,
                principal.user_id,
                starts_at,
            )
            .await?;
            (Some(coupon), discount)
        }
        None => (None, 0),
    };
    let total = (gross_total - discount).max(0);
    let policy = policy_of(&state, organization_id).await?;
    let booking_id = Uuid::new_v4();

    // Reserve item resources atomically; release everything created so
    // far on any conflict (no partial booking).
    let hold_resource_id = hold
        .as_ref()
        .and_then(|hold| uuid_of(&hold.payload, "resourceId"));
    let mut created_reservations: Vec<Uuid> = Vec::new();
    let mut reserve_error: Option<ApiError> = None;
    for item in &items {
        let Some(resource_id) = uuid_of(item, "resourceId") else {
            continue;
        };
        let item_start = parse_datetime(s(item, "startsAt")).unwrap_or(starts_at);
        let item_end = parse_datetime(s(item, "endsAt")).unwrap_or(ends_at);
        if item_end <= item_start {
            reserve_error = Some(ApiError::validation(
                "items",
                "INVALID_VALUE",
                "Thời gian hạng mục không hợp lệ.",
            ));
            break;
        }
        // The converted hold already reserves this resource/interval.
        if hold.is_some()
            && hold_resource_id == Some(resource_id)
            && overlaps(
                item_start,
                item_end,
                parse_datetime(s(
                    &hold.as_ref().map_or(json!({}), |h| h.payload.clone()),
                    "startsAt",
                ))
                .unwrap_or(starts_at),
                parse_datetime(s(
                    &hold.as_ref().map_or(json!({}), |h| h.payload.clone()),
                    "endsAt",
                ))
                .unwrap_or(ends_at),
            )
        {
            continue;
        }
        let resource = match get_scoped(&state, RESOURCES, organization_id, resource_id).await {
            Ok(resource) => resource,
            Err(error) => {
                reserve_error = Some(error);
                break;
            }
        };
        let blocking: Vec<Value> = match resource_conflicts(
            &state,
            organization_id,
            &resource,
            item_start,
            item_end,
            None,
        )
        .await
        {
            Ok(conflicts) => conflicts
                .into_iter()
                .filter(|conflict| s(conflict, "type") != Some("reservation"))
                .collect(),
            Err(error) => {
                reserve_error = Some(error);
                break;
            }
        };
        if !blocking.is_empty() {
            reserve_error = Some(resource_unavailable(&blocking));
            break;
        }
        match reserve_resource(
            &state,
            organization_id,
            &resource,
            item_start,
            item_end,
            None,
            Some(booking_id),
        )
        .await
        {
            Ok(Some(reservation_id)) => created_reservations.push(reservation_id),
            Ok(None) => {
                reserve_error = Some(resource_unavailable(&[json!({
                    "type": "reservation",
                    "startsAt": item_start,
                    "endsAt": item_end,
                    "resourceId": resource_id,
                })]));
                break;
            }
            Err(error) => {
                reserve_error = Some(error);
                break;
            }
        }
    }
    if let Some(error) = reserve_error {
        for reservation_id in created_reservations {
            let _ = state.store.release_reservation(reservation_id).await;
        }
        return Err(error);
    }

    let status = if hold.is_some() {
        "held"
    } else {
        "deposit_pending"
    };
    let mut booking = create_entity_with_id(
        &state,
        BOOKINGS,
        booking_id,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "weddingProjectId": project_id,
            "coupleUserId": principal.user_id,
            "quoteId": quote.id,
            "requestId": request.id,
            "vendorName": s(&quote.payload, "vendorName").unwrap_or_default(),
            "status": status,
            "startsAt": starts_at,
            "endsAt": ends_at,
            "location": s(&body, "location").unwrap_or_default(),
            "items": items,
            "extras": [],
            "history": [],
            "grossTotalVnd": gross_total,
            "discountVnd": discount,
            "totalVnd": total,
            "couponCode": coupon.as_ref().and_then(|c| s(&c.payload, "code").map(str::to_owned)),
            "couponId": coupon.as_ref().map(|c| c.id),
            "couponCostBearer": coupon.as_ref().map(|c| s(&c.payload, "costBearer").unwrap_or("vendor").to_owned()),
            "referralCode": s(&body, "referralCode"),
            "holdId": hold.as_ref().map(|h| h.id),
            "policySnapshot": policy.clone(),
            "contractSignedAt": null,
            "acceptedAt": null,
            "completedAt": null,
        }),
    )
    .await?;
    append_history(
        &mut booking,
        status,
        principal.user_id,
        "Tạo booking từ báo giá đã duyệt.",
    );
    let booking = save_entity(&state, &booking).await?;

    // Convert the hold reservation to this booking.
    if let Some(mut hold) = hold.clone() {
        if let Some(reservation_id) = uuid_of(&hold.payload, "reservationId") {
            if let Ok(mut reservation) = get_entity(&state, RESERVATIONS, reservation_id).await {
                set(&mut reservation.payload, "bookingId", json!(booking.id));
                let _ = save_entity(&state, &reservation).await;
            }
        }
        set(&mut hold.payload, "status", json!("converted"));
        set(&mut hold.payload, "bookingId", json!(booking.id));
        let _ = save_entity(&state, &hold).await;
    }

    // Coupon redemption record + usage counter.
    if let Some(mut coupon) = coupon {
        create_entity(
            &state,
            COUPON_REDEMPTIONS,
            Some(coupon.id),
            json!({
                "couponId": coupon.id,
                "code": s(&coupon.payload, "code").unwrap_or_default(),
                "userId": principal.user_id,
                "organizationId": organization_id,
                "bookingId": booking.id,
                "amountVnd": gross_total,
                "discountVnd": discount,
                "costBearer": s(&coupon.payload, "costBearer").unwrap_or("vendor"),
            }),
        )
        .await?;
        let used = i(&coupon.payload, "usedCount") + 1;
        set(&mut coupon.payload, "usedCount", json!(used));
        save_entity(&state, &coupon).await?;
    }

    // Auto payment schedule from policy (assumed split labelled in the
    // policy): deposit now, prepayment 7 days before, remaining on the
    // event day. Percentages are configuration, not commitments.
    let deposit_percent = f(&policy, "depositPercent").clamp(0.0, 100.0);
    let prepay_percent = f(&policy, "prepayPercent").clamp(0.0, 100.0 - deposit_percent);
    let deposit_amount = percent_of(total, deposit_percent);
    let prepay_amount = percent_of(total, prepay_percent);
    let remaining_amount = (total - deposit_amount - prepay_amount).max(0);
    let deposit_due = hold
        .as_ref()
        .and_then(|hold| parse_datetime(s(&hold.payload, "expiresAt")))
        .unwrap_or_else(|| Utc::now() + hold_duration(&policy));
    if deposit_amount > 0 || total == 0 {
        create_receivable(
            &state,
            organization_id,
            &booking,
            "deposit",
            deposit_amount,
            deposit_due,
            "Đặt cọc giữ lịch",
        )
        .await?;
    }
    if prepay_amount > 0 {
        create_receivable(
            &state,
            organization_id,
            &booking,
            "prepayment",
            prepay_amount,
            starts_at - Duration::days(7),
            "Thanh toán trước sự kiện",
        )
        .await?;
    }
    if remaining_amount > 0 {
        create_receivable(
            &state,
            organization_id,
            &booking,
            "remaining",
            remaining_amount,
            starts_at,
            "Quyết toán phần còn lại",
        )
        .await?;
    }
    let asset_deposit = i(&body, "assetDepositVnd");
    if asset_deposit > 0 {
        create_receivable(
            &state,
            organization_id,
            &booking,
            "security_deposit",
            asset_deposit,
            deposit_due,
            "Ký quỹ tài sản (váy/thiết bị)",
        )
        .await?;
    }

    sync_vendor_tracking(
        &state,
        project_id,
        organization_id,
        s(&quote.payload, "vendorName").unwrap_or_default(),
        s(&request.payload, "category").unwrap_or_default(),
        "booked",
        Some(quote.id),
        Some(booking.id),
    )
    .await;
    notify_org_managers(
        &state,
        organization_id,
        "booking_created",
        "Có booking mới từ báo giá đã duyệt, đang chờ đặt cọc.",
    )
    .await;
    notify_user(
        &state,
        principal.user_id,
        Some(organization_id),
        "deposit_due",
        "Booking đã được tạo. Hãy đặt cọc đúng hạn để khóa lịch chính thức.",
    )
    .await;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "booking.create",
        "booking",
        booking.id,
        json!({ "totalVnd": total, "discountVnd": discount }),
    )
    .await;
    Ok(created(
        &request_id.0,
        booking_detail_view(&state, &booking).await?,
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BookingListQuery {
    status: Option<String>,
    organization_id: Option<Uuid>,
}

async fn list_bookings(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<BookingListQuery>,
) -> ApiResult<Response> {
    let mut bookings: Vec<_> = all(&state, BOOKINGS)
        .await?
        .into_iter()
        .filter(|booking| booking_party(&principal, booking).is_some())
        .filter(|booking| {
            query
                .status
                .as_deref()
                .is_none_or(|status| s(&booking.payload, "status") == Some(status))
        })
        .filter(|booking| {
            query
                .organization_id
                .is_none_or(|org_id| booking.scope_id == Some(org_id))
        })
        .collect();
    bookings.sort_by_key(|booking| std::cmp::Reverse(booking.created_at));
    let mut items = Vec::new();
    for booking in &bookings {
        items.push(booking_detail_view(&state, booking).await?);
    }
    Ok(ok(&request_id.0, json!({ "items": items })))
}

async fn get_booking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    Ok(ok(
        &request_id.0,
        booking_detail_view(&state, &booking).await?,
    ))
}

fn transition_allowed(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("inquiry", "held" | "deposit_pending" | "cancelled")
            | ("held", "deposit_pending" | "confirmed" | "cancelled")
            | ("deposit_pending", "confirmed" | "cancelled")
            | (
                "confirmed",
                "in_progress" | "completed" | "cancelled" | "no_show" | "disputed"
            )
            | (
                "in_progress",
                "completed" | "cancelled" | "no_show" | "disputed"
            )
            | ("completed", "disputed")
            | (
                "disputed",
                "confirmed" | "in_progress" | "completed" | "cancelled"
            )
    )
}

/// Shared completion path (#42 review gate + #67 commission + #33
/// tracking done). Caller has already checked vendor role + state.
async fn complete_booking_internal(
    state: &AppState,
    mut booking: MarketplaceEntity,
    actor: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let organization_id = org_of(&booking)?;
    let now = Utc::now();
    set(&mut booking.payload, "status", json!("completed"));
    set(&mut booking.payload, "completedAt", json!(now));
    append_history(
        &mut booking,
        "completed",
        actor,
        "Nhà cung cấp đánh dấu hoàn thành.",
    );
    let booking = save_entity(state, &booking).await?;
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        state
            .store
            .record_booking_completion(BookingCompletion {
                booking_id: booking.id,
                wedding_project_id: uuid_of(&booking.payload, "weddingProjectId"),
                couple_user_id,
                organization_id,
                completed_at: now,
            })
            .await?;
        notify_user(
            state,
            couple_user_id,
            Some(organization_id),
            "booking_confirmed",
            "Booking đã hoàn thành. Bạn có thể nghiệm thu và đánh giá nhà cung cấp.",
        )
        .await;
    }
    accrue_commission(state, &booking).await?;
    sync_vendor_tracking(
        state,
        uuid_of(&booking.payload, "weddingProjectId"),
        organization_id,
        s(&booking.payload, "vendorName").unwrap_or_default(),
        "",
        "done",
        uuid_of(&booking.payload, "quoteId"),
        Some(booking.id),
    )
    .await;
    audit_booking(
        state,
        Some(organization_id),
        actor,
        "booking.complete",
        "booking",
        booking.id,
        json!({}),
    )
    .await;
    Ok(booking)
}

/// Cancel a booking: release reservations, cancel unpaid receivables,
/// claw back commission, notify waitlist + both sides.
async fn cancel_booking_internal(
    state: &AppState,
    mut booking: MarketplaceEntity,
    actor: Uuid,
    reason: &str,
) -> ApiResult<MarketplaceEntity> {
    let organization_id = org_of(&booking)?;
    set(&mut booking.payload, "status", json!("cancelled"));
    set(&mut booking.payload, "cancelledAt", json!(Utc::now()));
    append_history(&mut booking, "cancelled", actor, reason);
    let booking = save_entity(state, &booking).await?;
    let booking_id = booking.id;
    release_reservations_where(state, |reservation| {
        uuid_of(&reservation.payload, "bookingId") == Some(booking_id)
    })
    .await?;
    for mut receivable in receivables_of_booking(state, booking_id).await? {
        if matches!(
            s(&receivable.payload, "status"),
            Some("pending" | "partially_paid" | "overdue")
        ) && i(&receivable.payload, "paidVnd") == 0
        {
            set(&mut receivable.payload, "status", json!("cancelled"));
            save_entity(state, &receivable).await?;
        }
    }
    clawback_commission(state, &booking).await?;
    let detail = "Booking đã bị hủy; lịch tài nguyên đã được giải phóng.";
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        notify_user(
            state,
            couple_user_id,
            Some(organization_id),
            "booking_cancelled",
            detail,
        )
        .await;
    }
    notify_org_managers(state, organization_id, "booking_cancelled", detail).await;
    audit_booking(
        state,
        Some(organization_id),
        actor,
        "booking.cancel",
        "booking",
        booking.id,
        json!({ "reason": reason }),
    )
    .await;
    Ok(booking)
}

async fn transition_booking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (mut booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    require_enum(&body, "to", BOOKING_STATES, "")?;
    let to = s(&body, "to").unwrap_or_default().to_owned();
    let from = s(&booking.payload, "status")
        .unwrap_or("inquiry")
        .to_owned();
    if !transition_allowed(&from, &to) {
        return Err(ApiError::conflict(
            "INVALID_TRANSITION",
            "Chuyển trạng thái booking này không hợp lệ.",
        ));
    }
    // Role gates per target state.
    match to.as_str() {
        "in_progress" | "completed" | "no_show" | "confirmed" => {
            if party == Party::Couple {
                return Err(ApiError::forbidden());
            }
            require_org_roles(&principal, org_of(&booking)?, ORG_MANAGERS)?;
        }
        _ => {}
    }
    let reason = s(&body, "reason").unwrap_or_default().to_owned();
    let booking = match to.as_str() {
        "completed" => complete_booking_internal(&state, booking, principal.user_id).await?,
        "cancelled" => {
            // Direct cancel still computes + records the refund per the
            // policy snapshot; approval/payout follow the refund flow.
            let refund = compute_and_create_refund(
                &state,
                &booking,
                principal.user_id,
                party,
                &reason,
                i(&body, "incurredCostsVnd"),
                i(&body, "damageVnd"),
                true,
            )
            .await?;
            let _ = refund;
            cancel_booking_internal(&state, booking, principal.user_id, &reason).await?
        }
        "disputed" => {
            set(&mut booking.payload, "previousStatus", json!(from));
            set(&mut booking.payload, "status", json!("disputed"));
            append_history(&mut booking, "disputed", principal.user_id, &reason);
            save_entity(&state, &booking).await?
        }
        _ => {
            set(&mut booking.payload, "status", json!(to));
            append_history(&mut booking, &to, principal.user_id, &reason);
            save_entity(&state, &booking).await?
        }
    };
    Ok(ok(
        &request_id.0,
        booking_detail_view(&state, &booking).await?,
    ))
}

async fn complete_booking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    require_org_roles(&principal, org_of(&booking)?, ORG_MANAGERS)?;
    let from = s(&booking.payload, "status").unwrap_or_default();
    if !matches!(from, "confirmed" | "in_progress") {
        return Err(ApiError::conflict(
            "INVALID_TRANSITION",
            "Chỉ hoàn thành booking đã xác nhận hoặc đang thực hiện.",
        ));
    }
    let booking = complete_booking_internal(&state, booking, principal.user_id).await?;
    Ok(ok(
        &request_id.0,
        booking_detail_view(&state, &booking).await?,
    ))
}

async fn accept_booking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (mut booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    if party != Party::Couple {
        return Err(ApiError::forbidden());
    }
    set(&mut booking.payload, "acceptedAt", json!(Utc::now()));
    let current_status = s(&booking.payload, "status")
        .unwrap_or("completed")
        .to_owned();
    append_history(
        &mut booking,
        &current_status,
        principal.user_id,
        "Cặp đôi nghiệm thu/bàn giao.",
    );
    let booking = save_entity(&state, &booking).await?;
    Ok(ok(
        &request_id.0,
        booking_detail_view(&state, &booking).await?,
    ))
}

// ---------------------------------------------------------------------------
// Electronic contracts (#59)
// ---------------------------------------------------------------------------

fn render_contract_body(
    booking: &MarketplaceEntity,
    organization_name: &str,
    couple_name: &str,
    version: i64,
) -> String {
    let policy = booking
        .payload
        .get("policySnapshot")
        .cloned()
        .unwrap_or_else(|| default_policy(booking.scope_id.unwrap_or_default()));
    let mut items_text = String::new();
    for item in arr(&booking.payload, "items") {
        let _ = writeln!(
            items_text,
            "- {} x {}: {} VND",
            s(item, "name").unwrap_or_default(),
            item.get("quantity").cloned().unwrap_or(json!(1)),
            i(item, "amountVnd")
        );
    }
    let mut tiers_text = String::new();
    for tier in arr(&policy, "cancellationTiers") {
        let _ = writeln!(
            tiers_text,
            "- Hủy trước từ {} ngày: hoàn {}% phần đã thu (sau chi phí phát sinh có chứng từ)",
            i(tier, "minDaysBefore"),
            f(tier, "refundPercent")
        );
    }
    format!(
        "HỢP ĐỒNG DỊCH VỤ CƯỚI (bản {version})\n\
         Nhà cung cấp: {organization_name}\n\
         Cặp đôi: {couple_name}\n\
         Thời gian thực hiện: {} đến {}\n\
         Địa điểm: {}\n\
         Hạng mục:\n{items_text}\
         Tổng giá trị: {} VND (đã giảm {} VND)\n\
         Đặt cọc: {}% tổng giá trị để khóa lịch. Thanh toán trước: {}%. Phần còn lại quyết toán khi thực hiện.\n\
         Chính sách hủy/hoàn tiền theo bậc:\n{tiers_text}\
         Cặp đôi thanh toán thẳng vào tài khoản của nhà cung cấp; nền tảng Wedding Hub không giữ tiền của cặp đôi, chỉ đối soát và ghi nhận.\n\
         Tiền đặt cọc, thanh toán trước và ký quỹ tài sản là các khoản riêng, xử lý theo đúng loại tiền khi hủy và khi lập chứng từ.\n\
         Hai bên ký điện tử bằng OTP; bản hợp đồng đã ký là bất biến, thay đổi bằng phụ lục phiên bản mới.",
        s(&booking.payload, "startsAt").unwrap_or_default(),
        s(&booking.payload, "endsAt").unwrap_or_default(),
        s(&booking.payload, "location").unwrap_or_default(),
        i(&booking.payload, "totalVnd"),
        i(&booking.payload, "discountVnd"),
        f(&policy, "depositPercent"),
        f(&policy, "prepayPercent"),
    )
}

async fn contracts_of_booking(
    state: &AppState,
    booking_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    let mut items: Vec<_> = all(state, CONTRACTS)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking_id))
        .collect();
    items.sort_by_key(|entity| i(&entity.payload, "version"));
    Ok(items)
}

async fn create_contract(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let draft = body.as_ref().is_some_and(|Json(body)| b(body, "draft"));
    let existing = contracts_of_booking(&state, booking_id).await?;
    let version = existing
        .iter()
        .map(|contract| i(&contract.payload, "version"))
        .max()
        .unwrap_or(0)
        + 1;
    let organization_name = state
        .store
        .organization_by_id(organization_id)
        .await?
        .map_or_else(String::new, |org| org.name);
    let couple_name = match uuid_of(&booking.payload, "coupleUserId") {
        Some(couple_user_id) => state
            .store
            .user_by_id(couple_user_id)
            .await?
            .map_or_else(String::new, |user| user.display_name),
        None => String::new(),
    };
    let body_text = render_contract_body(&booking, &organization_name, &couple_name, version);
    let contract = create_entity(
        &state,
        CONTRACTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "weddingProjectId": booking.payload.get("weddingProjectId").cloned().unwrap_or(Value::Null),
            "coupleUserId": booking.payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
            "quoteId": booking.payload.get("quoteId").cloned().unwrap_or(Value::Null),
            "version": version,
            "templateVersion": "v1-assumed",
            "parentId": null,
            "body": body_text,
            "bodyHash": hash_token(&body_text),
            "status": if draft { "draft" } else { "sent" },
            "signatures": [],
            "viewLog": [],
            "policySnapshot": booking.payload.get("policySnapshot").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    if !draft {
        if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
            notify_user(
                &state,
                couple_user_id,
                Some(organization_id),
                "contract_sent",
                "Nhà cung cấp đã gửi hợp đồng điện tử. Hãy đọc kỹ điều khoản cọc/hủy trước khi ký.",
            )
            .await;
        }
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "contract.create",
        "contract",
        contract.id,
        json!({ "version": version }),
    )
    .await;
    Ok(created(&request_id.0, entity_view(&contract)))
}

async fn load_contract_party(
    state: &AppState,
    principal: &Principal,
    contract_id: Uuid,
) -> ApiResult<(MarketplaceEntity, MarketplaceEntity, Party)> {
    let contract = get_entity(state, CONTRACTS, contract_id).await?;
    let booking_id = uuid_of(&contract.payload, "bookingId").ok_or_else(ApiError::not_found)?;
    let booking = get_entity(state, BOOKINGS, booking_id).await?;
    match booking_party(principal, &booking) {
        Some(party) => Ok((contract, booking, party)),
        None => Err(ApiError::not_found()),
    }
}

async fn get_contract(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(contract_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (mut contract, _booking, party) =
        load_contract_party(&state, &principal, contract_id).await?;
    // View log is signing evidence (#59); the body itself never changes.
    let mut view_log = arr(&contract.payload, "viewLog").to_vec();
    view_log.push(json!({
        "userId": principal.user_id,
        "role": match party { Party::Couple => "couple", Party::Vendor => "vendor", Party::Admin => "admin" },
        "at": Utc::now(),
    }));
    set(&mut contract.payload, "viewLog", json!(view_log));
    let contract = save_entity(&state, &contract).await?;
    Ok(ok(&request_id.0, entity_view(&contract)))
}

async fn contract_otp(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(contract_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (mut contract, _booking, party) =
        load_contract_party(&state, &principal, contract_id).await?;
    if party == Party::Admin {
        return Err(ApiError::forbidden());
    }
    if s(&contract.payload, "status") == Some("signed") {
        return Err(ApiError::conflict(
            "CONTRACT_ALREADY_SIGNED",
            "Hợp đồng đã ký đủ hai bên.",
        ));
    }
    let otp = format!("{:06}", rand::random::<u32>() % 1_000_000);
    let expires_at = Utc::now() + Duration::minutes(10);
    set(
        &mut contract.payload,
        "otpHash",
        json!(hash_token(&format!(
            "{otp}:{}:{}",
            contract.id, principal.user_id
        ))),
    );
    set(&mut contract.payload, "otpExpiresAt", json!(expires_at));
    set(&mut contract.payload, "otpUserId", json!(principal.user_id));
    save_entity(&state, &contract).await?;
    let _ = notifications::notify(
        &state,
        principal.user_id,
        contract.scope_id,
        "contract_otp",
        &[("token", &otp)],
    )
    .await;
    let mut response = json!({
        "sent": true,
        "expiresAt": expires_at,
        "channel": "notification_outbox",
    });
    // Development convenience only: production never returns the OTP.
    if state.config.app_env != "production" {
        set(&mut response, "devOtp", json!(otp));
    }
    Ok(ok(&request_id.0, response))
}

async fn sign_contract_internal(
    state: &AppState,
    principal: &Principal,
    contract_id: Uuid,
    body: &Value,
) -> ApiResult<MarketplaceEntity> {
    let (mut contract, mut booking, party) =
        load_contract_party(state, principal, contract_id).await?;
    if party == Party::Admin {
        return Err(ApiError::forbidden());
    }
    if !b(body, "agree") {
        return Err(ApiError::validation(
            "agree",
            "REQUIRED",
            "Bạn cần xác nhận đồng ý với nội dung hợp đồng trước khi ký.",
        ));
    }
    require_fields(body, &["signerName", "otp"])?;
    let signer_name = s(body, "signerName").unwrap_or_default().trim().to_owned();
    let otp = s(body, "otp").unwrap_or_default().trim().to_owned();
    let role = match party {
        Party::Couple => "couple",
        Party::Vendor => "vendor",
        Party::Admin => "admin",
    };
    if arr(&contract.payload, "signatures")
        .iter()
        .any(|signature| s(signature, "role") == Some(role))
    {
        return Err(ApiError::conflict(
            "CONTRACT_ALREADY_SIGNED",
            "Bên của bạn đã ký hợp đồng này.",
        ));
    }
    let otp_valid = uuid_of(&contract.payload, "otpUserId") == Some(principal.user_id)
        && parse_datetime(s(&contract.payload, "otpExpiresAt"))
            .is_some_and(|expires| expires > Utc::now())
        && s(&contract.payload, "otpHash")
            == Some(hash_token(&format!("{otp}:{}:{}", contract.id, principal.user_id)).as_str());
    if !otp_valid {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "OTP_INVALID",
            "Mã OTP không đúng hoặc đã hết hạn.",
        ));
    }
    let signed_at = Utc::now();
    let body_hash = s(&contract.payload, "bodyHash")
        .unwrap_or_default()
        .to_owned();
    let signature_hash = hash_token(&format!(
        "{body_hash}:{signer_name}:{}:{signed_at}",
        principal.user_id
    ));
    let mut signatures = arr(&contract.payload, "signatures").to_vec();
    signatures.push(json!({
        "userId": principal.user_id,
        "role": role,
        "signerName": signer_name,
        "signedAt": signed_at,
        "hash": signature_hash,
    }));
    let both_signed = ["couple", "vendor"].iter().all(|needed| {
        signatures
            .iter()
            .any(|signature| s(signature, "role") == Some(needed))
    });
    set(&mut contract.payload, "signatures", json!(signatures));
    set(
        &mut contract.payload,
        "status",
        json!(if both_signed {
            "signed"
        } else {
            "partially_signed"
        }),
    );
    // OTP is single-use.
    set(&mut contract.payload, "otpHash", Value::Null);
    set(&mut contract.payload, "otpExpiresAt", Value::Null);
    let contract = save_entity(state, &contract).await?;
    if both_signed {
        set(&mut booking.payload, "contractSignedAt", json!(signed_at));
        let current_status = s(&booking.payload, "status")
            .unwrap_or("deposit_pending")
            .to_owned();
        append_history(
            &mut booking,
            &current_status,
            principal.user_id,
            "Hợp đồng đã ký đủ hai bên.",
        );
        save_entity(state, &booking).await?;
    }
    let organization_id = org_of(&contract)?;
    let detail = if both_signed {
        "Hợp đồng đã được ký đủ hai bên."
    } else {
        "Một bên đã ký hợp đồng, đang chờ bên còn lại."
    };
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        notify_user(
            state,
            couple_user_id,
            Some(organization_id),
            "contract_signed",
            detail,
        )
        .await;
    }
    notify_org_managers(state, organization_id, "contract_signed", detail).await;
    audit_booking(
        state,
        Some(organization_id),
        principal.user_id,
        "contract.sign",
        "contract",
        contract.id,
        json!({ "role": role, "bothSigned": both_signed }),
    )
    .await;
    Ok(contract)
}

async fn sign_contract(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(contract_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let contract = sign_contract_internal(&state, &principal, contract_id, &body).await?;
    Ok(ok(&request_id.0, entity_view(&contract)))
}

async fn sign_appendix(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((_contract_id, appendix_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    // An appendix is itself a contract version; signing it is signing
    // that version.
    let contract = sign_contract_internal(&state, &principal, appendix_id, &body).await?;
    Ok(ok(&request_id.0, entity_view(&contract)))
}

async fn create_appendix_internal(
    state: &AppState,
    principal: &Principal,
    contract_id: Uuid,
    body: &Value,
) -> ApiResult<MarketplaceEntity> {
    let (contract, booking, _party) = load_contract_party(state, principal, contract_id).await?;
    let organization_id = org_of(&contract)?;
    require_org_roles(principal, organization_id, ORG_MANAGERS)?;
    require_fields(body, &["note"])?;
    let note = s(body, "note").unwrap_or_default().to_owned();
    let changes = body.get("changes").cloned().unwrap_or_else(|| json!({}));
    let existing = contracts_of_booking(state, booking.id).await?;
    let version = existing
        .iter()
        .map(|item| i(&item.payload, "version"))
        .max()
        .unwrap_or(0)
        + 1;
    // Signed (and any existing) contract bodies are immutable: the
    // appendix is a new version carrying the old body plus the change.
    let old_body = s(&contract.payload, "body").unwrap_or_default().to_owned();
    let new_body = format!(
        "{old_body}\n\nPHỤ LỤC (bản {version}, thay đổi so với bản {}):\n{note}\nChi tiết thay đổi: {changes}",
        i(&contract.payload, "version")
    );
    let appendix = create_entity(
        state,
        CONTRACTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "weddingProjectId": booking.payload.get("weddingProjectId").cloned().unwrap_or(Value::Null),
            "coupleUserId": booking.payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
            "quoteId": booking.payload.get("quoteId").cloned().unwrap_or(Value::Null),
            "version": version,
            "templateVersion": s(&contract.payload, "templateVersion").unwrap_or("v1-assumed"),
            "parentId": contract.id,
            "appendixNote": note,
            "changes": changes,
            "body": new_body,
            "bodyHash": hash_token(&new_body),
            "status": "sent",
            "signatures": [],
            "viewLog": [],
            "policySnapshot": contract.payload.get("policySnapshot").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        notify_user(
            state,
            couple_user_id,
            Some(organization_id),
            "contract_sent",
            "Nhà cung cấp đã gửi phụ lục hợp đồng để ký.",
        )
        .await;
    }
    audit_booking(
        state,
        Some(organization_id),
        principal.user_id,
        "contract.appendix",
        "contract",
        appendix.id,
        json!({ "parentId": contract.id, "version": version }),
    )
    .await;
    Ok(appendix)
}

async fn create_appendix(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(contract_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let appendix = create_appendix_internal(&state, &principal, contract_id, &body).await?;
    Ok(created(&request_id.0, entity_view(&appendix)))
}

/// PATCH never edits a contract in place: it creates an appendix
/// version, so a signed body stays byte-identical (#59).
async fn patch_contract(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(contract_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let appendix = create_appendix_internal(&state, &principal, contract_id, &body).await?;
    Ok(created(&request_id.0, entity_view(&appendix)))
}

// ---------------------------------------------------------------------------
// Payment schedule, VietQR, reconciliation (#60-#63)
// ---------------------------------------------------------------------------

async fn get_payment_schedule(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let receivables = receivables_of_booking(&state, booking.id).await?;
    let (paid, security_paid) = paid_totals(&receivables);
    Ok(ok(
        &request_id.0,
        json!({
            "bookingId": booking.id,
            "totalVnd": i(&booking.payload, "totalVnd"),
            "paidVnd": paid,
            "securityDepositPaidVnd": security_paid,
            "items": receivables.iter().map(receivable_view).collect::<Vec<_>>(),
        }),
    ))
}

async fn post_payment_schedule(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let existing = receivables_of_booking(&state, booking_id).await?;
    if existing.iter().any(|item| i(&item.payload, "paidVnd") > 0) {
        return Err(ApiError::conflict(
            "SCHEDULE_LOCKED",
            "Lịch thanh toán đã có khoản thu, không thay toàn bộ được nữa.",
        ));
    }
    let raw_items = if arr(&body, "items").is_empty() {
        body.as_array().cloned().unwrap_or_default()
    } else {
        arr(&body, "items").to_vec()
    };
    if raw_items.is_empty() {
        return Err(ApiError::validation(
            "items",
            "REQUIRED",
            "Lịch thanh toán cần ít nhất một mốc.",
        ));
    }
    // Validate everything before replacing the old schedule.
    let mut validated = Vec::new();
    for item in &raw_items {
        require_enum(item, "kind", RECEIVABLE_KINDS, "")?;
        let amount = i(item, "amountVnd");
        if amount < 0 {
            return Err(ApiError::validation(
                "amountVnd",
                "INVALID_VALUE",
                "Số tiền mốc thanh toán không được âm.",
            ));
        }
        let due_at = require_datetime(item, "dueAt")?;
        validated.push((
            s(item, "kind").unwrap_or_default().to_owned(),
            amount,
            due_at,
            s(item, "label").unwrap_or_default().to_owned(),
        ));
    }
    for item in existing {
        state
            .store
            .delete_marketplace_entity(RECEIVABLES, item.id)
            .await?;
    }
    let mut created_items = Vec::new();
    for (kind, amount, due_at, label) in validated {
        created_items.push(
            create_receivable(
                &state,
                organization_id,
                &booking,
                &kind,
                amount,
                due_at,
                &label,
            )
            .await?,
        );
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "payment_schedule.replace",
        "booking",
        booking.id,
        json!({ "items": created_items.len() }),
    )
    .await;
    Ok(ok(
        &request_id.0,
        json!({
            "bookingId": booking.id,
            "items": created_items.iter().map(receivable_view).collect::<Vec<_>>(),
        }),
    ))
}

async fn load_receivable_party(
    state: &AppState,
    principal: &Principal,
    receivable_id: Uuid,
) -> ApiResult<(MarketplaceEntity, MarketplaceEntity, Party)> {
    let receivable = get_entity(state, RECEIVABLES, receivable_id).await?;
    let booking_id = uuid_of(&receivable.payload, "bookingId").ok_or_else(ApiError::not_found)?;
    let booking = get_entity(state, BOOKINGS, booking_id).await?;
    match booking_party(principal, &booking) {
        Some(party) => Ok((receivable, booking, party)),
        None => Err(ApiError::not_found()),
    }
}

async fn get_receivable(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(receivable_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (receivable, _booking, _party) =
        load_receivable_party(&state, &principal, receivable_id).await?;
    Ok(ok(&request_id.0, receivable_view(&receivable)))
}

/// `EMVCo` TLV field: 2-digit id + 2-digit length + value.
fn tlv(id: &str, value: &str) -> String {
    format!("{id}{:02}{value}", value.len())
}

/// `CRC16-CCITT` (poly `0x1021`, init `0xFFFF`) used by `VietQR`/`EMVCo`.
/// Check value: `crc16_ccitt(b"123456789") == 0x29B1`.
fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for byte in data {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Build a dynamic `VietQR` (NAPAS) `EMVCo` payload for one receivable:
/// merchant account GUID A000000727, bank BIN + account, service
/// QRIBFTTA, currency 704 (VND), amount, country VN, account name and
/// the reconciliation code in additional data field 62/08 (#61).
fn vietqr_payload(
    bank_bin: &str,
    bank_account_no: &str,
    bank_account_name: &str,
    amount_vnd: i64,
    reconciliation_code: &str,
) -> String {
    let merchant = format!(
        "{}{}{}",
        tlv("00", "A000000727"),
        tlv(
            "01",
            &format!("{}{}", tlv("00", bank_bin), tlv("01", bank_account_no))
        ),
        tlv("02", "QRIBFTTA")
    );
    let additional = tlv("08", reconciliation_code);
    let mut payload = format!(
        "{}{}{}{}{}{}{}",
        tlv("00", "01"),
        tlv("01", "12"),
        tlv("38", &merchant),
        tlv("53", "704"),
        tlv("54", &amount_vnd.to_string()),
        tlv("58", "VN"),
        tlv("59", bank_account_name),
    );
    payload.push_str(&tlv("62", &additional));
    payload.push_str("6304");
    let crc = crc16_ccitt(payload.as_bytes());
    let _ = write!(payload, "{crc:04X}");
    payload
}

async fn receivable_vietqr(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(receivable_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (receivable, _booking, _party) =
        load_receivable_party(&state, &principal, receivable_id).await?;
    let organization_id = org_of(&receivable)?;
    let policy = policy_of(&state, organization_id).await?;
    let bank_bin = s(&policy, "bankBin").unwrap_or_default().trim().to_owned();
    let bank_account_no = s(&policy, "bankAccountNo")
        .unwrap_or_default()
        .trim()
        .to_owned();
    let bank_account_name = s(&policy, "bankAccountName")
        .unwrap_or_default()
        .trim()
        .to_owned();
    if bank_bin.is_empty() || bank_account_no.is_empty() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "BANK_NOT_CONFIGURED",
            "Nhà cung cấp chưa cấu hình tài khoản ngân hàng nhận VietQR.",
        ));
    }
    let remaining =
        (i(&receivable.payload, "amountVnd") - i(&receivable.payload, "paidVnd")).max(0);
    let amount = if remaining > 0 {
        remaining
    } else {
        i(&receivable.payload, "amountVnd")
    };
    let code = s(&receivable.payload, "reconciliationCode")
        .unwrap_or_default()
        .to_owned();
    let payload = vietqr_payload(
        &bank_bin,
        &bank_account_no,
        &bank_account_name,
        amount,
        &code,
    );
    Ok(ok(
        &request_id.0,
        json!({
            "receivableId": receivable.id,
            "payload": payload,
            "reconciliationCode": code,
            "amountVnd": amount,
            "bankBin": bank_bin,
            "bankAccountNo": bank_account_no,
            "bankAccountName": bank_account_name,
            "note": "Chuyển thẳng vào tài khoản nhà cung cấp; giữ nguyên nội dung mã đối soát để hệ thống tự khớp. Không xác nhận bằng ảnh chụp màn hình.",
        }),
    ))
}

/// Apply a payment to a receivable: paid amount/status, ledger entry,
/// deposit-paid auto-confirm, notifications. Shared by bank
/// reconciliation, manual assignment and manual payments (#62).
#[expect(
    clippy::too_many_arguments,
    reason = "aggregate helper mirrors the stored payload fields"
)]
async fn apply_payment(
    state: &AppState,
    mut receivable: MarketplaceEntity,
    amount_vnd: i64,
    method: &str,
    bank_ref: Option<&str>,
    evidence_note: &str,
    payer_name: &str,
    actor: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let organization_id = org_of(&receivable)?;
    let booking_id = uuid_of(&receivable.payload, "bookingId");
    let paid = i(&receivable.payload, "paidVnd") + amount_vnd;
    let amount = i(&receivable.payload, "amountVnd");
    let status = if paid >= amount {
        "paid"
    } else if paid > 0 {
        "partially_paid"
    } else {
        "pending"
    };
    let mut payments = arr(&receivable.payload, "payments").to_vec();
    payments.push(json!({
        "amountVnd": amount_vnd,
        "method": method,
        "bankRef": bank_ref,
        "evidenceNote": evidence_note,
        "payerName": payer_name,
        "actorUserId": actor,
        "at": Utc::now(),
    }));
    set(&mut receivable.payload, "paidVnd", json!(paid));
    set(&mut receivable.payload, "status", json!(status));
    set(&mut receivable.payload, "payments", json!(payments));
    if status == "paid" {
        set(&mut receivable.payload, "paidAt", json!(Utc::now()));
    }
    let receivable = save_entity(state, &receivable).await?;
    record_ledger(
        state,
        organization_id,
        booking_id,
        &format!(
            "payment_{}",
            s(&receivable.payload, "kind").unwrap_or("remaining")
        ),
        amount_vnd,
        Some(receivable.id),
        "Thu tiền trực tiếp vào tài khoản nhà cung cấp; nền tảng chỉ ghi nhận đối soát.",
    )
    .await?;

    // Deposit paid locks the calendar: held/deposit_pending -> confirmed.
    if let Some(booking_id) = booking_id {
        if let Ok(mut booking) = get_entity(state, BOOKINGS, booking_id).await {
            let deposit_paid = receivables_of_booking(state, booking_id)
                .await?
                .iter()
                .filter(|item| s(&item.payload, "kind") == Some("deposit"))
                .all(|item| s(&item.payload, "status") == Some("paid"));
            let current = s(&booking.payload, "status").unwrap_or_default().to_owned();
            if deposit_paid && matches!(current.as_str(), "held" | "deposit_pending") {
                set(&mut booking.payload, "status", json!("confirmed"));
                append_history(
                    &mut booking,
                    "confirmed",
                    actor,
                    "Đặt cọc đã đối soát khớp mã và số tiền.",
                );
                save_entity(state, &booking).await?;
                if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
                    notify_user(
                        state,
                        couple_user_id,
                        Some(organization_id),
                        "booking_confirmed",
                        "Đặt cọc đã được đối soát, lịch của bạn đã khóa chính thức.",
                    )
                    .await;
                }
                notify_org_managers(
                    state,
                    organization_id,
                    "booking_confirmed",
                    "Đặt cọc đã đối soát khớp; booking đã xác nhận.",
                )
                .await;
            }
            if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
                notify_user(
                    state,
                    couple_user_id,
                    Some(organization_id),
                    "payment_received",
                    &format!("Đã ghi nhận thanh toán {amount_vnd} VND cho booking của bạn."),
                )
                .await;
            }
        }
    }
    audit_booking(
        state,
        Some(organization_id),
        actor,
        "payment.apply",
        "receivable",
        receivable.id,
        json!({ "amountVnd": amount_vnd, "method": method }),
    )
    .await;
    Ok(receivable)
}

async fn manual_payment(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(receivable_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (receivable, _booking, _party) =
        load_receivable_party(&state, &principal, receivable_id).await?;
    require_org_roles(&principal, org_of(&receivable)?, ORG_MANAGERS)?;
    require_fields(&body, &["evidenceNote"])?;
    require_enum(&body, "method", &["cash", "bank_transfer"], "cash")?;
    let amount = i(&body, "amountVnd");
    let remaining =
        (i(&receivable.payload, "amountVnd") - i(&receivable.payload, "paidVnd")).max(0);
    if amount <= 0 || amount > remaining {
        return Err(ApiError::validation(
            "amountVnd",
            "INVALID_VALUE",
            "Số tiền thu phải dương và không vượt phần còn thiếu.",
        ));
    }
    let receivable = apply_payment(
        &state,
        receivable,
        amount,
        s(&body, "method").unwrap_or("cash"),
        s(&body, "bankRef"),
        s(&body, "evidenceNote").unwrap_or_default(),
        s(&body, "payerName").unwrap_or_default(),
        principal.user_id,
    )
    .await?;
    Ok(created(&request_id.0, receivable_view(&receivable)))
}

fn normalize_bank_content(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_uppercase()
}

async fn create_bank_transaction(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_fields(&body, &["bankRef", "content"])?;
    let amount = i(&body, "amountVnd");
    if amount <= 0 {
        return Err(ApiError::validation(
            "amountVnd",
            "INVALID_VALUE",
            "Số tiền giao dịch phải dương.",
        ));
    }
    let bank_ref = s(&body, "bankRef").unwrap_or_default().trim().to_owned();
    let content = s(&body, "content").unwrap_or_default().to_owned();
    // Dedupe by bank reference: a replayed webhook/report returns the
    // existing transaction and never applies money twice (#62).
    if let Some(existing) = all(&state, BANK_TRANSACTIONS)
        .await?
        .into_iter()
        .find(|tx| {
            tx.scope_id == Some(organization_id)
                && s(&tx.payload, "bankRef") == Some(bank_ref.as_str())
        })
    {
        let mut view = entity_view(&existing);
        set(&mut view, "duplicate", json!(true));
        return Ok(ok(&request_id.0, view));
    }
    let occurred_at = parse_datetime(s(&body, "occurredAt")).unwrap_or_else(Utc::now);
    let normalized = normalize_bank_content(&content);
    let receivables: Vec<_> = all(&state, RECEIVABLES)
        .await?
        .into_iter()
        .filter(|item| {
            item.scope_id == Some(organization_id)
                && matches!(
                    s(&item.payload, "status"),
                    Some("pending" | "partially_paid" | "overdue")
                )
        })
        .collect();
    let matched_by_code = receivables.iter().find(|item| {
        s(&item.payload, "reconciliationCode")
            .is_some_and(|code| normalized.contains(&normalize_bank_content(code)))
    });

    let (status, receivable_id, case_reason) = match matched_by_code {
        Some(receivable) => {
            let remaining =
                (i(&receivable.payload, "amountVnd") - i(&receivable.payload, "paidVnd")).max(0);
            if amount == remaining {
                ("matched", Some(receivable.id), None)
            } else {
                ("unmatched", Some(receivable.id), Some("amount_mismatch"))
            }
        }
        None => ("unmatched", None, Some("no_reconciliation_code")),
    };

    let transaction = create_entity(
        &state,
        BANK_TRANSACTIONS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "amountVnd": amount,
            "content": content,
            "bankRef": bank_ref,
            "occurredAt": occurred_at,
            "status": status,
            "receivableId": receivable_id,
            "reportedBy": principal.user_id,
        }),
    )
    .await?;

    let mut view = entity_view(&transaction);
    if status == "matched" {
        if let Some(receivable) = matched_by_code.cloned() {
            let receivable = apply_payment(
                &state,
                receivable,
                amount,
                "bank_transfer",
                Some(&bank_ref),
                "Đối soát tự động: khớp mã và số tiền.",
                "",
                principal.user_id,
            )
            .await?;
            set(&mut view, "receivable", receivable_view(&receivable));
        }
    } else {
        // Unmatched money waits in the reconciliation queue; it is
        // never guessed onto a booking and never confirmed by photo.
        let case = create_entity(
            &state,
            RECONCILIATION_CASES,
            Some(organization_id),
            json!({
                "organizationId": organization_id,
                "bankTransactionId": transaction.id,
                "receivableId": receivable_id,
                "amountVnd": amount,
                "content": s(&transaction.payload, "content").unwrap_or_default(),
                "bankRef": bank_ref,
                "reason": case_reason.unwrap_or("unmatched"),
                "status": "open",
            }),
        )
        .await?;
        set(&mut view, "reconciliationCase", entity_view(&case));
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "bank_transaction.report",
        "bank_transaction",
        transaction.id,
        json!({ "status": status, "amountVnd": amount }),
    )
    .await;
    Ok(created(&request_id.0, view))
}

async fn list_bank_transactions(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let mut items: Vec<_> = all(&state, BANK_TRANSACTIONS)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn list_reconciliation_cases(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let mut items: Vec<_> = all(&state, RECONCILIATION_CASES)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn resolve_reconciliation_case(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, case_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_fields(&body, &["receivableId", "reason"])?;
    let mut case = get_scoped(&state, RECONCILIATION_CASES, organization_id, case_id).await?;
    if s(&case.payload, "status") != Some("open") {
        return Err(ApiError::conflict(
            "CASE_ALREADY_RESOLVED",
            "Trường hợp đối soát này đã được xử lý.",
        ));
    }
    let receivable_id = uuid_of(&body, "receivableId").ok_or_else(ApiError::not_found)?;
    let receivable = get_scoped(&state, RECEIVABLES, organization_id, receivable_id).await?;
    let amount = i(&case.payload, "amountVnd");
    let remaining =
        (i(&receivable.payload, "amountVnd") - i(&receivable.payload, "paidVnd")).max(0);
    if amount > remaining {
        return Err(ApiError::validation(
            "receivableId",
            "INVALID_VALUE",
            "Số tiền giao dịch vượt phần còn thiếu của khoản thu được chọn.",
        ));
    }
    let bank_ref = s(&case.payload, "bankRef").unwrap_or_default().to_owned();
    let receivable = apply_payment(
        &state,
        receivable,
        amount,
        "bank_transfer",
        Some(&bank_ref),
        s(&body, "reason").unwrap_or_default(),
        "",
        principal.user_id,
    )
    .await?;
    set(&mut case.payload, "status", json!("resolved"));
    set(&mut case.payload, "receivableId", json!(receivable_id));
    set(
        &mut case.payload,
        "resolutionReason",
        json!(s(&body, "reason").unwrap_or_default()),
    );
    set(&mut case.payload, "resolvedBy", json!(principal.user_id));
    set(&mut case.payload, "resolvedAt", json!(Utc::now()));
    let case = save_entity(&state, &case).await?;
    if let Some(tx_id) = uuid_of(&case.payload, "bankTransactionId") {
        if let Ok(mut tx) = get_entity(&state, BANK_TRANSACTIONS, tx_id).await {
            set(&mut tx.payload, "status", json!("matched"));
            set(&mut tx.payload, "receivableId", json!(receivable_id));
            let _ = save_entity(&state, &tx).await;
        }
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "reconciliation_case.resolve",
        "reconciliation_case",
        case.id,
        json!({ "receivableId": receivable_id }),
    )
    .await;
    let mut view = entity_view(&case);
    set(&mut view, "receivable", receivable_view(&receivable));
    Ok(ok(&request_id.0, view))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReceivableListQuery {
    status: Option<String>,
}

async fn list_org_receivables(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Query(query): Query<ReceivableListQuery>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let items: Vec<Value> = all(&state, RECEIVABLES)
        .await?
        .iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .filter(|entity| {
            query
                .status
                .as_deref()
                .is_none_or(|status| s(&entity.payload, "status") == Some(status))
        })
        .map(receivable_view)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

/// Vendor-triggered overdue scan (#60 reminders): marks overdue
/// milestones and notifies couples; also reminds deposits due within
/// 48 hours. Dedupe: one reminder per receivable per day.
async fn run_payment_reminders(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let now = Utc::now();
    let mut overdue_marked = 0;
    let mut reminded = 0;
    for mut receivable in all(&state, RECEIVABLES).await? {
        if receivable.scope_id != Some(organization_id)
            || !matches!(
                s(&receivable.payload, "status"),
                Some("pending" | "partially_paid" | "overdue")
            )
        {
            continue;
        }
        let Some(due_at) = parse_datetime(s(&receivable.payload, "dueAt")) else {
            continue;
        };
        let is_overdue = due_at < now;
        let due_soon = !is_overdue
            && due_at <= now + Duration::hours(48)
            && s(&receivable.payload, "kind") == Some("deposit");
        if !is_overdue && !due_soon {
            continue;
        }
        let last_reminder = parse_datetime(s(&receivable.payload, "lastReminderAt"));
        if last_reminder.is_some_and(|last| last > now - Duration::days(1)) {
            continue;
        }
        if is_overdue && s(&receivable.payload, "status") != Some("overdue") {
            set(&mut receivable.payload, "status", json!("overdue"));
            overdue_marked += 1;
        }
        set(&mut receivable.payload, "lastReminderAt", json!(now));
        let receivable = save_entity(&state, &receivable).await?;
        if let Some(couple_user_id) = uuid_of(&receivable.payload, "coupleUserId") {
            notify_user(
                &state,
                couple_user_id,
                Some(organization_id),
                if is_overdue {
                    "payment_overdue"
                } else {
                    "deposit_due"
                },
                &format!(
                    "Khoản {} còn thiếu {} VND, hạn {}.",
                    s(&receivable.payload, "label").unwrap_or("thanh toán"),
                    (i(&receivable.payload, "amountVnd") - i(&receivable.payload, "paidVnd"))
                        .max(0),
                    due_at.format("%d/%m/%Y")
                ),
            )
            .await;
            reminded += 1;
        }
    }
    Ok(ok(
        &request_id.0,
        json!({ "overdueMarked": overdue_marked, "reminded": reminded }),
    ))
}

async fn list_ledger_entries(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_OWNER)?;
    let mut items: Vec<_> = all(&state, LEDGER)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    let balance: i64 = items
        .iter()
        .map(|entity| i(&entity.payload, "amountVnd"))
        .sum();
    let mut view = items_view(&items);
    set(&mut view, "balanceVnd", json!(balance));
    Ok(ok(&request_id.0, view))
}

// ---------------------------------------------------------------------------
// Cancel / reschedule / refunds (#64, #65)
// ---------------------------------------------------------------------------

/// Compute and record a refund from the booking's policy snapshot:
/// refund = max(0, paid - incurred) * tier% ; security deposit is
/// refunded separately in full minus proven damage. Credit alternative
/// equals the cash amount.
#[expect(
    clippy::too_many_arguments,
    reason = "aggregate helper mirrors the stored payload fields"
)]
async fn compute_and_create_refund(
    state: &AppState,
    booking: &MarketplaceEntity,
    requested_by: Uuid,
    requester_party: Party,
    reason: &str,
    incurred_costs_vnd: i64,
    damage_vnd: i64,
    cancel_booking: bool,
) -> ApiResult<MarketplaceEntity> {
    let organization_id = org_of(booking)?;
    let receivables = receivables_of_booking(state, booking.id).await?;
    let (paid_total, security_paid) = paid_totals(&receivables);
    let starts_at = parse_datetime(s(&booking.payload, "startsAt")).unwrap_or_else(Utc::now);
    let days_before = (starts_at - Utc::now()).num_days();
    let policy = booking
        .payload
        .get("policySnapshot")
        .cloned()
        .unwrap_or_else(|| default_policy(organization_id));
    let percent = refund_percent_for_days(arr(&policy, "cancellationTiers"), days_before);
    let refundable_base = (paid_total - incurred_costs_vnd.max(0)).max(0);
    let refund_amount = percent_of(refundable_base, percent);
    let security_refund = (security_paid - damage_vnd.max(0)).max(0);
    create_entity(
        state,
        REFUNDS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "coupleUserId": booking.payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
            "status": "requested",
            "mode": "refund",
            "reason": reason,
            "requestedBy": requested_by,
            "requesterRole": match requester_party {
                Party::Couple => "couple",
                Party::Vendor => "vendor",
                Party::Admin => "admin",
            },
            "paidTotalVnd": paid_total,
            "incurredCostsVnd": incurred_costs_vnd.max(0),
            "daysBeforeEvent": days_before,
            "refundPercent": percent,
            "refundAmountVnd": refund_amount,
            "securityDepositPaidVnd": security_paid,
            "damageVnd": damage_vnd.max(0),
            "securityRefundVnd": security_refund,
            "amountVnd": refund_amount + security_refund,
            "creditAmountVnd": refund_amount + security_refund,
            "cancelBooking": cancel_booking,
            "fourEyesThresholdVnd": i(&policy, "fourEyesThresholdVnd"),
        }),
    )
    .await
}

async fn create_cancel_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    let status = s(&booking.payload, "status").unwrap_or_default();
    if matches!(status, "cancelled" | "no_show" | "completed") {
        return Err(ApiError::conflict(
            "INVALID_TRANSITION",
            "Booking đã kết thúc, không yêu cầu hủy được nữa.",
        ));
    }
    let reason = s(&body, "reason").unwrap_or_default().to_owned();
    let refund = compute_and_create_refund(
        &state,
        &booking,
        principal.user_id,
        party,
        &reason,
        i(&body, "incurredCostsVnd"),
        i(&body, "damageVnd"),
        true,
    )
    .await?;
    let change = create_entity(
        &state,
        CHANGE_REQUESTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "kind": "cancel",
            "status": "pending",
            "reason": reason,
            "evidenceNote": s(&body, "evidenceNote").unwrap_or_default(),
            "incurredCostsVnd": i(&body, "incurredCostsVnd"),
            "requestedBy": principal.user_id,
            "requesterRole": s(&refund.payload, "requesterRole").unwrap_or_default(),
            "refundId": refund.id,
        }),
    )
    .await?;
    // Booking status stays until the other party decides.
    let mut view = entity_view(&change);
    set(&mut view, "refund", entity_view(&refund));
    set(
        &mut view,
        "calculation",
        json!({
            "paidTotalVnd": i(&refund.payload, "paidTotalVnd"),
            "incurredCostsVnd": i(&refund.payload, "incurredCostsVnd"),
            "daysBeforeEvent": i(&refund.payload, "daysBeforeEvent"),
            "refundPercent": f(&refund.payload, "refundPercent"),
            "refundAmountVnd": i(&refund.payload, "refundAmountVnd"),
            "securityRefundVnd": i(&refund.payload, "securityRefundVnd"),
            "creditAmountVnd": i(&refund.payload, "creditAmountVnd"),
        }),
    );
    notify_org_managers(
        &state,
        organization_id,
        "booking_cancelled",
        "Có yêu cầu hủy booking đang chờ bên còn lại xác nhận bảng tính hoàn tiền.",
    )
    .await;
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        notify_user(
            &state,
            couple_user_id,
            Some(organization_id),
            "booking_cancelled",
            "Yêu cầu hủy booking đã được ghi nhận kèm bảng tính hoàn tiền.",
        )
        .await;
    }
    Ok(created(&request_id.0, view))
}

async fn create_reschedule_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    let status = s(&booking.payload, "status").unwrap_or_default();
    if matches!(status, "cancelled" | "no_show" | "completed") {
        return Err(ApiError::conflict(
            "INVALID_TRANSITION",
            "Booking đã kết thúc, không đổi ngày được nữa.",
        ));
    }
    let (new_starts_at, new_ends_at) = require_interval(&body, "newStartsAt", "newEndsAt")?;
    // Re-check every reserved resource at the new time, excluding this
    // booking's own reservations, before the old date is released (#64).
    let resource_ids: Vec<Uuid> = all(&state, RESERVATIONS)
        .await?
        .into_iter()
        .filter(|reservation| {
            s(&reservation.payload, "status") == Some("active")
                && uuid_of(&reservation.payload, "bookingId") == Some(booking_id)
        })
        .filter_map(|reservation| uuid_of(&reservation.payload, "resourceId"))
        .collect();
    for resource_id in &resource_ids {
        let resource = get_scoped(&state, RESOURCES, organization_id, *resource_id).await?;
        let conflicts = resource_conflicts(
            &state,
            organization_id,
            &resource,
            new_starts_at,
            new_ends_at,
            Some(booking_id),
        )
        .await?;
        if !conflicts.is_empty() {
            return Err(resource_unavailable(&conflicts));
        }
    }
    let policy = booking
        .payload
        .get("policySnapshot")
        .cloned()
        .unwrap_or_else(|| default_policy(organization_id));
    let starts_at = parse_datetime(s(&booking.payload, "startsAt")).unwrap_or_else(Utc::now);
    let days_before = (starts_at - Utc::now()).num_days();
    let free = days_before >= i(&policy, "rescheduleFreeDays");
    let change = create_entity(
        &state,
        CHANGE_REQUESTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "kind": "reschedule",
            "status": "pending",
            "reason": s(&body, "reason").unwrap_or_default(),
            "newStartsAt": new_starts_at,
            "newEndsAt": new_ends_at,
            "seasonalPriceDiffVnd": i(&body, "seasonalPriceDiffVnd"),
            "feeVnd": 0,
            "freeReschedule": free,
            "daysBeforeEvent": days_before,
            "requestedBy": principal.user_id,
            "requesterRole": match party {
                Party::Couple => "couple",
                Party::Vendor => "vendor",
                Party::Admin => "admin",
            },
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&change)))
}

async fn list_change_requests(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (_booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let items: Vec<_> = all(&state, CHANGE_REQUESTS)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn decide_change_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((booking_id, change_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    let mut change = get_entity(&state, CHANGE_REQUESTS, change_id).await?;
    if uuid_of(&change.payload, "bookingId") != Some(booking_id) {
        return Err(ApiError::not_found());
    }
    if s(&change.payload, "status") != Some("pending") {
        return Err(ApiError::conflict(
            "CHANGE_ALREADY_DECIDED",
            "Yêu cầu thay đổi này đã được xử lý.",
        ));
    }
    // The other party decides; platform admin may arbitrate.
    let requester_role = s(&change.payload, "requesterRole")
        .unwrap_or_default()
        .to_owned();
    let decider_role = match party {
        Party::Couple => "couple",
        Party::Vendor => "vendor",
        Party::Admin => "admin",
    };
    if decider_role == requester_role {
        return Err(ApiError::forbidden());
    }
    if party == Party::Vendor {
        require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    }
    require_enum(&body, "decision", &["approve", "reject"], "")?;
    let decision = s(&body, "decision").unwrap_or_default().to_owned();
    set(
        &mut change.payload,
        "status",
        json!(if decision == "approve" {
            "approved"
        } else {
            "rejected"
        }),
    );
    set(&mut change.payload, "decidedBy", json!(principal.user_id));
    set(&mut change.payload, "decidedAt", json!(Utc::now()));

    if decision == "reject" {
        if let Some(refund_id) = uuid_of(&change.payload, "refundId") {
            if let Ok(mut refund) = get_entity(&state, REFUNDS, refund_id).await {
                set(&mut refund.payload, "status", json!("rejected"));
                let _ = save_entity(&state, &refund).await;
            }
        }
        let change = save_entity(&state, &change).await?;
        return Ok(ok(&request_id.0, entity_view(&change)));
    }

    match s(&change.payload, "kind").unwrap_or_default() {
        "cancel" => {
            require_enum(&body, "mode", &["refund", "credit"], "refund")?;
            let mode = s(&body, "mode").unwrap_or("refund").to_owned();
            set(&mut change.payload, "mode", json!(mode));
            let change = save_entity(&state, &change).await?;
            if let Some(refund_id) = uuid_of(&change.payload, "refundId") {
                if let Ok(mut refund) = get_entity(&state, REFUNDS, refund_id).await {
                    set(&mut refund.payload, "mode", json!(mode));
                    set(
                        &mut refund.payload,
                        "status",
                        json!(if mode == "credit" {
                            "credit_issued"
                        } else {
                            "approved"
                        }),
                    );
                    set(&mut refund.payload, "approvedBy", json!(principal.user_id));
                    set(&mut refund.payload, "approvedAt", json!(Utc::now()));
                    save_entity(&state, &refund).await?;
                    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
                        notify_user(
                            &state,
                            couple_user_id,
                            Some(organization_id),
                            "refund_approved",
                            if mode == "credit" {
                                "Yêu cầu hủy đã được duyệt theo hình thức bảo lưu credit."
                            } else {
                                "Yêu cầu hủy và bảng tính hoàn tiền đã được duyệt."
                            },
                        )
                        .await;
                    }
                }
            }
            let booking = cancel_booking_internal(
                &state,
                booking,
                principal.user_id,
                s(&change.payload, "reason").unwrap_or_default(),
            )
            .await?;
            let mut view = entity_view(&change);
            set(
                &mut view,
                "booking",
                booking_detail_view(&state, &booking).await?,
            );
            Ok(ok(&request_id.0, view))
        }
        "reschedule" => {
            let new_starts_at = require_datetime(&change.payload, "newStartsAt")?;
            let new_ends_at = require_datetime(&change.payload, "newEndsAt")?;
            let seasonal_diff = if body.get("seasonalPriceDiffVnd").is_some() {
                i(&body, "seasonalPriceDiffVnd")
            } else {
                i(&change.payload, "seasonalPriceDiffVnd")
            };
            let fee = i(&body, "feeVnd");
            // Create new reservations first; only then release the old
            // ones, so a conflict leaves the original date intact.
            let old_reservations: Vec<_> = all(&state, RESERVATIONS)
                .await?
                .into_iter()
                .filter(|reservation| {
                    s(&reservation.payload, "status") == Some("active")
                        && uuid_of(&reservation.payload, "bookingId") == Some(booking_id)
                })
                .collect();
            let mut new_reservation_ids = Vec::new();
            let mut failure: Option<ApiError> = None;
            for old in &old_reservations {
                let Some(resource_id) = uuid_of(&old.payload, "resourceId") else {
                    continue;
                };
                let resource =
                    match get_scoped(&state, RESOURCES, organization_id, resource_id).await {
                        Ok(resource) => resource,
                        Err(error) => {
                            failure = Some(error);
                            break;
                        }
                    };
                // Keep each item's offset relative to the booking start.
                let old_booking_start =
                    parse_datetime(s(&booking.payload, "startsAt")).unwrap_or(new_starts_at);
                let raw_start =
                    parse_datetime(s(&old.payload, "rawStartsAt")).unwrap_or(old_booking_start);
                let raw_end = parse_datetime(s(&old.payload, "rawEndsAt"))
                    .unwrap_or(old_booking_start + Duration::hours(1));
                let offset = raw_start - old_booking_start;
                let duration = raw_end - raw_start;
                match reserve_resource(
                    &state,
                    organization_id,
                    &resource,
                    new_starts_at + offset,
                    new_starts_at + offset + duration,
                    uuid_of(&old.payload, "holdId"),
                    Some(booking_id),
                )
                .await
                {
                    Ok(Some(reservation_id)) => new_reservation_ids.push(reservation_id),
                    Ok(None) => {
                        failure = Some(resource_unavailable(&[json!({
                            "type": "reservation",
                            "startsAt": new_starts_at,
                            "endsAt": new_ends_at,
                            "resourceId": resource_id,
                        })]));
                        break;
                    }
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                }
            }
            if let Some(error) = failure {
                for reservation_id in new_reservation_ids {
                    let _ = state.store.release_reservation(reservation_id).await;
                }
                return Err(error);
            }
            for old in &old_reservations {
                state.store.release_reservation(old.id).await?;
                if let (Some(resource_id), Some(start), Some(end)) = (
                    uuid_of(&old.payload, "resourceId"),
                    parse_datetime(s(&old.payload, "rawStartsAt")),
                    parse_datetime(s(&old.payload, "rawEndsAt")),
                ) {
                    notify_waitlist(&state, organization_id, resource_id, start, end).await;
                }
            }
            let mut booking = booking;
            set(&mut booking.payload, "startsAt", json!(new_starts_at));
            set(&mut booking.payload, "endsAt", json!(new_ends_at));
            let total_delta = seasonal_diff + fee;
            if total_delta != 0 {
                let new_total = (i(&booking.payload, "totalVnd") + total_delta).max(0);
                set(&mut booking.payload, "totalVnd", json!(new_total));
            }
            let current_status = s(&booking.payload, "status")
                .unwrap_or("confirmed")
                .to_owned();
            append_history(
                &mut booking,
                &current_status,
                principal.user_id,
                &format!(
                    "Đổi ngày theo yêu cầu đã duyệt; chênh lệch giá mùa vụ {seasonal_diff} VND, phí đổi {fee} VND, cọc được giữ nguyên."
                ),
            );
            set(
                &mut booking.payload,
                "appendixNote",
                json!(format!(
                    "Phụ lục đổi ngày: {} đến {}, chênh lệch {total_delta} VND.",
                    new_starts_at.to_rfc3339(),
                    new_ends_at.to_rfc3339()
                )),
            );
            let booking = save_entity(&state, &booking).await?;
            if total_delta > 0 {
                create_receivable(
                    &state,
                    organization_id,
                    &booking,
                    "remaining",
                    total_delta,
                    new_starts_at,
                    "Chênh lệch đổi ngày/phí đổi lịch",
                )
                .await?;
            }
            set(
                &mut change.payload,
                "seasonalPriceDiffVnd",
                json!(seasonal_diff),
            );
            set(&mut change.payload, "feeVnd", json!(fee));
            let change = save_entity(&state, &change).await?;
            let mut view = entity_view(&change);
            set(
                &mut view,
                "booking",
                booking_detail_view(&state, &booking).await?,
            );
            Ok(ok(&request_id.0, view))
        }
        _ => Err(ApiError::validation(
            "kind",
            "INVALID_VALUE",
            "Loại yêu cầu thay đổi không hợp lệ.",
        )),
    }
}

async fn create_booking_refund(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    let refund = compute_and_create_refund(
        &state,
        &booking,
        principal.user_id,
        party,
        s(&body, "reason").unwrap_or_default(),
        i(&body, "incurredCostsVnd"),
        i(&body, "damageVnd"),
        b(&body, "cancelBooking"),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&refund)))
}

async fn load_refund_party(
    state: &AppState,
    principal: &Principal,
    refund_id: Uuid,
) -> ApiResult<(MarketplaceEntity, MarketplaceEntity, Party)> {
    let refund = get_entity(state, REFUNDS, refund_id).await?;
    let booking_id = uuid_of(&refund.payload, "bookingId").ok_or_else(ApiError::not_found)?;
    let booking = get_entity(state, BOOKINGS, booking_id).await?;
    match booking_party(principal, &booking) {
        Some(party) => Ok((refund, booking, party)),
        None => Err(ApiError::not_found()),
    }
}

async fn get_refund(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(refund_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (refund, _booking, _party) = load_refund_party(&state, &principal, refund_id).await?;
    Ok(ok(&request_id.0, entity_view(&refund)))
}

async fn approve_refund(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(refund_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (mut refund, booking, party) = load_refund_party(&state, &principal, refund_id).await?;
    let organization_id = org_of(&refund)?;
    // Approver is the vendor owner or a platform admin.
    let approver_ok =
        party == Party::Admin || principal.role_in_org(organization_id) == Some(ROLE_VENDOR_OWNER);
    if !approver_ok {
        return Err(ApiError::forbidden());
    }
    if s(&refund.payload, "status") != Some("requested") {
        return Err(ApiError::conflict(
            "REFUND_NOT_PENDING",
            "Yêu cầu hoàn tiền này đã được xử lý.",
        ));
    }
    require_enum(&body, "decision", &["approve", "reject"], "approve")?;
    let decision = s(&body, "decision").unwrap_or("approve").to_owned();
    require_enum(&body, "mode", &["refund", "credit"], "refund")?;
    let mode = s(&body, "mode").unwrap_or("refund").to_owned();
    // Four-eyes: above the (assumed/configured) threshold the approver
    // must differ from the requester.
    let amount = i(&refund.payload, "amountVnd");
    let threshold = i(&refund.payload, "fourEyesThresholdVnd");
    if decision == "approve"
        && amount > threshold
        && uuid_of(&refund.payload, "requestedBy") == Some(principal.user_id)
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "FOUR_EYES_REQUIRED",
            "Khoản hoàn vượt ngưỡng cần người duyệt khác người yêu cầu (bốn mắt).",
        ));
    }
    set(&mut refund.payload, "mode", json!(mode));
    set(
        &mut refund.payload,
        "status",
        json!(match (decision.as_str(), mode.as_str()) {
            ("reject", _) => "rejected",
            (_, "credit") => "credit_issued",
            _ => "approved",
        }),
    );
    set(&mut refund.payload, "approvedBy", json!(principal.user_id));
    set(&mut refund.payload, "approvedAt", json!(Utc::now()));
    let refund = save_entity(&state, &refund).await?;
    if decision == "approve" {
        if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
            notify_user(
                &state,
                couple_user_id,
                Some(organization_id),
                "refund_approved",
                "Yêu cầu hoàn tiền/bảo lưu credit đã được duyệt.",
            )
            .await;
        }
        if b(&refund.payload, "cancelBooking") && s(&booking.payload, "status") != Some("cancelled")
        {
            cancel_booking_internal(
                &state,
                booking,
                principal.user_id,
                s(&refund.payload, "reason").unwrap_or_default(),
            )
            .await?;
        }
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "refund.approve",
        "refund",
        refund.id,
        json!({ "decision": decision, "amountVnd": amount }),
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&refund)))
}

async fn pay_refund(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(refund_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (mut refund, booking, _party) = load_refund_party(&state, &principal, refund_id).await?;
    let organization_id = org_of(&refund)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_fields(&body, &["bankRef"])?;
    if s(&refund.payload, "status") != Some("approved") {
        return Err(ApiError::conflict(
            "REFUND_NOT_APPROVED",
            "Chỉ chi trả khoản hoàn đã được duyệt (credit bảo lưu không chi tiền mặt).",
        ));
    }
    let amount = i(&refund.payload, "amountVnd");
    set(&mut refund.payload, "status", json!("paid"));
    set(
        &mut refund.payload,
        "bankRef",
        json!(s(&body, "bankRef").unwrap_or_default()),
    );
    set(&mut refund.payload, "paidAt", json!(Utc::now()));
    set(&mut refund.payload, "paidBy", json!(principal.user_id));
    let refund = save_entity(&state, &refund).await?;
    record_ledger(
        &state,
        organization_id,
        Some(booking.id),
        "refund_paid",
        -amount,
        Some(refund.id),
        "Nhà cung cấp hoàn tiền thẳng cho người trả; nền tảng ghi nhận và đảo hoa hồng nếu có.",
    )
    .await?;
    clawback_commission(&state, &booking).await?;
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        notify_user(
            &state,
            couple_user_id,
            Some(organization_id),
            "refund_paid",
            &format!("Tiền hoàn {amount} VND đã được nhà cung cấp chuyển khoản."),
        )
        .await;
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "refund.pay",
        "refund",
        refund.id,
        json!({ "amountVnd": amount }),
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&refund)))
}

async fn admin_list_refunds(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut items = all(&state, REFUNDS).await?;
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    Ok(ok(&request_id.0, items_view(&items)))
}

// ---------------------------------------------------------------------------
// Waitlist (#69), onsite extras (#70)
// ---------------------------------------------------------------------------

async fn create_waitlist_entry(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(
        &body,
        &["organizationId", "desiredStartsAt", "desiredEndsAt"],
    )?;
    let organization_id = uuid_of(&body, "organizationId").ok_or_else(ApiError::not_found)?;
    require_org_exists(&state, organization_id).await?;
    let (starts_at, ends_at) = require_interval(&body, "desiredStartsAt", "desiredEndsAt")?;
    let resource_id = uuid_of(&body, "resourceId");
    if let Some(resource_id) = resource_id {
        get_scoped(&state, RESOURCES, organization_id, resource_id).await?;
    }
    if let Some(project_id) = uuid_of(&body, "weddingProjectId") {
        require_project_editor(&state, project_id, principal.user_id).await?;
    }
    let entry = create_entity(
        &state,
        WAITLIST,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "resourceId": resource_id,
            "desiredStartsAt": starts_at,
            "desiredEndsAt": ends_at,
            "note": s(&body, "note").unwrap_or_default(),
            "coupleUserId": principal.user_id,
            "weddingProjectId": uuid_of(&body, "weddingProjectId"),
            "status": "waiting",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&entry)))
}

async fn list_own_waitlist(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let items: Vec<_> = all(&state, WAITLIST)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "coupleUserId") == Some(principal.user_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn list_org_waitlist(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    let items: Vec<_> = all(&state, WAITLIST)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn create_onsite_extra(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (mut booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    require_org_roles(&principal, organization_id, ORG_MEMBERS)?;
    require_fields(&body, &["name"])?;
    let quantity = body.get("quantity").and_then(Value::as_f64).unwrap_or(1.0);
    let unit_price = i(&body, "unitPriceVnd");
    if quantity <= 0.0 || unit_price < 0 {
        return Err(ApiError::validation(
            "quantity",
            "INVALID_VALUE",
            "Số lượng phải dương và đơn giá không âm.",
        ));
    }
    let unit: f64 = unit_price.to_string().parse().unwrap_or(0.0);
    let extra = json!({
        "id": Uuid::new_v4(),
        "name": s(&body, "name").unwrap_or_default(),
        "quantity": body.get("quantity").cloned().unwrap_or(json!(1)),
        "unitPriceVnd": unit_price,
        "amountVnd": money_from_float(quantity * unit),
        "status": "pending",
        "createdBy": principal.user_id,
        "createdAt": Utc::now(),
    });
    let mut extras = arr(&booking.payload, "extras").to_vec();
    extras.push(extra.clone());
    set(&mut booking.payload, "extras", json!(extras));
    save_entity(&state, &booking).await?;
    Ok(created(&request_id.0, extra))
}

async fn confirm_onsite_extra(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((booking_id, extra_id)): Path<(Uuid, Uuid)>,
    _body: Option<Json<Value>>,
) -> ApiResult<Response> {
    let (mut booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    let mut extras = arr(&booking.payload, "extras").to_vec();
    let Some(extra) = extras
        .iter_mut()
        .find(|extra| uuid_of(extra, "id") == Some(extra_id))
    else {
        return Err(ApiError::not_found());
    };
    if s(extra, "status") == Some("confirmed") {
        return Err(ApiError::conflict(
            "EXTRA_ALREADY_CONFIRMED",
            "Phát sinh này đã được xác nhận.",
        ));
    }
    set(extra, "status", json!("confirmed"));
    set(extra, "confirmedBy", json!(principal.user_id));
    set(extra, "confirmedAt", json!(Utc::now()));
    let amount = i(extra, "amountVnd");
    let extra_view = extra.clone();
    set(&mut booking.payload, "extras", json!(extras));
    let new_total = i(&booking.payload, "totalVnd") + amount;
    set(&mut booking.payload, "totalVnd", json!(new_total));
    let current_status = s(&booking.payload, "status")
        .unwrap_or("in_progress")
        .to_owned();
    append_history(
        &mut booking,
        &current_status,
        principal.user_id,
        &format!("Xác nhận phát sinh tại sự kiện: {amount} VND."),
    );
    let booking = save_entity(&state, &booking).await?;
    if amount > 0 {
        let due_at = parse_datetime(s(&booking.payload, "endsAt")).unwrap_or_else(Utc::now);
        create_receivable(
            &state,
            organization_id,
            &booking,
            "remaining",
            amount,
            due_at,
            "Phát sinh tại sự kiện đã xác nhận",
        )
        .await?;
    }
    Ok(ok(&request_id.0, extra_view))
}

// ---------------------------------------------------------------------------
// Invoices (#66), settlement documents (#72)
// ---------------------------------------------------------------------------

async fn next_invoice_number(state: &AppState, organization_id: Uuid) -> ApiResult<String> {
    let count = all(state, INVOICES)
        .await?
        .iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .count();
    Ok(format!("WH-{}-{:06}", Utc::now().year(), count + 1))
}

async fn create_invoice(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_fields(&body, &["buyerName"])?;
    let receivable = match uuid_of(&body, "receivableId") {
        Some(receivable_id) => {
            let receivable =
                get_scoped(&state, RECEIVABLES, organization_id, receivable_id).await?;
            if uuid_of(&receivable.payload, "bookingId") != Some(booking_id) {
                return Err(ApiError::not_found());
            }
            Some(receivable)
        }
        None => None,
    };
    let receivable_kind = receivable
        .as_ref()
        .and_then(|item| s(&item.payload, "kind").map(str::to_owned));
    // Deposit / security deposit are not service revenue: receipt only.
    // Prepayment / remaining get a VAT invoice at collection time (#66).
    let kind = match receivable_kind.as_deref() {
        Some("deposit" | "security_deposit") => "receipt_only",
        _ => "vat_invoice",
    };
    let amount = if body.get("amountVnd").is_some() {
        i(&body, "amountVnd")
    } else if let Some(receivable) = &receivable {
        i(&receivable.payload, "amountVnd")
    } else {
        i(&booking.payload, "totalVnd")
    };
    if amount < 0 {
        return Err(ApiError::validation(
            "amountVnd",
            "INVALID_VALUE",
            "Số tiền hóa đơn không được âm.",
        ));
    }
    let invoice = create_entity(
        &state,
        INVOICES,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "receivableId": receivable.as_ref().map(|item| item.id),
            "receivableKind": receivable_kind,
            "number": next_invoice_number(&state, organization_id).await?,
            "kind": kind,
            "status": "issued",
            "buyerName": s(&body, "buyerName").unwrap_or_default(),
            "buyerTaxCode": s(&body, "buyerTaxCode"),
            "amountVnd": amount,
            "note": if kind == "receipt_only" {
                "Chứng từ thu tiền đặt cọc/ký quỹ, không lập hóa đơn VAT tại thời điểm nhận."
            } else {
                "Hóa đơn VAT cho khoản thanh toán dịch vụ."
            },
            "issuedBy": principal.user_id,
            "issuedAt": Utc::now(),
        }),
    )
    .await?;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "invoice.issue",
        "invoice",
        invoice.id,
        json!({ "kind": kind, "amountVnd": amount }),
    )
    .await;
    Ok(created(&request_id.0, entity_view(&invoice)))
}

async fn list_invoices(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (_booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let items: Vec<_> = all(&state, INVOICES)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn adjust_invoice(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(invoice_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["reason"])?;
    let mut original = get_entity(&state, INVOICES, invoice_id).await?;
    let organization_id = org_of(&original)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    if s(&original.payload, "status") == Some("adjusted") {
        return Err(ApiError::conflict(
            "INVOICE_ALREADY_ADJUSTED",
            "Hóa đơn này đã có bản điều chỉnh.",
        ));
    }
    let amount = if body.get("amountVnd").is_some() {
        i(&body, "amountVnd")
    } else {
        i(&original.payload, "amountVnd")
    };
    set(&mut original.payload, "status", json!("adjusted"));
    let original = save_entity(&state, &original).await?;
    let adjustment = create_entity(
        &state,
        INVOICES,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": original.payload.get("bookingId").cloned().unwrap_or(Value::Null),
            "receivableId": original.payload.get("receivableId").cloned().unwrap_or(Value::Null),
            "receivableKind": original.payload.get("receivableKind").cloned().unwrap_or(Value::Null),
            "number": next_invoice_number(&state, organization_id).await?,
            "kind": "adjustment",
            "status": "issued",
            "buyerName": s(&original.payload, "buyerName").unwrap_or_default(),
            "buyerTaxCode": original.payload.get("buyerTaxCode").cloned().unwrap_or(Value::Null),
            "amountVnd": amount,
            "adjustsInvoiceId": original.id,
            "adjustReason": s(&body, "reason").unwrap_or_default(),
            "issuedBy": principal.user_id,
            "issuedAt": Utc::now(),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&adjustment)))
}

async fn create_settlement_document(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    require_enum(
        &body,
        "kind",
        &["receipt", "confirmation", "liquidation"],
        "receipt",
    )?;
    let kind = s(&body, "kind").unwrap_or("receipt").to_owned();
    let status = s(&booking.payload, "status").unwrap_or_default();
    if kind == "liquidation" && !matches!(status, "completed" | "cancelled") {
        return Err(ApiError::conflict(
            "BOOKING_NOT_SETTLED",
            "Chỉ thanh lý khi booking đã hoàn thành hoặc đã hủy.",
        ));
    }
    let receivables = receivables_of_booking(&state, booking_id).await?;
    let (paid, security_paid) = paid_totals(&receivables);
    let refunds_paid: i64 = all(&state, REFUNDS)
        .await?
        .iter()
        .filter(|entity| {
            uuid_of(&entity.payload, "bookingId") == Some(booking_id)
                && s(&entity.payload, "status") == Some("paid")
        })
        .map(|entity| i(&entity.payload, "amountVnd"))
        .sum();
    let title = match kind.as_str() {
        "liquidation" => "BIÊN BẢN THANH LÝ HỢP ĐỒNG DỊCH VỤ CƯỚI",
        "confirmation" => "PHIẾU XÁC NHẬN DỊCH VỤ CƯỚI",
        _ => "BIÊN NHẬN THANH TOÁN DỊCH VỤ CƯỚI",
    };
    let document_body = format!(
        "{title}\nBooking: {}\nNhà cung cấp: {}\nThời gian: {} đến {}\nTổng giá trị: {} VND\nĐã thanh toán (không gồm ký quỹ): {} VND\nKý quỹ tài sản đã thu: {} VND\nĐã hoàn tiền: {} VND\nTrạng thái booking: {}\nCặp đôi thanh toán thẳng cho nhà cung cấp; nền tảng không giữ tiền.",
        booking.id,
        s(&booking.payload, "vendorName").unwrap_or_default(),
        s(&booking.payload, "startsAt").unwrap_or_default(),
        s(&booking.payload, "endsAt").unwrap_or_default(),
        i(&booking.payload, "totalVnd"),
        paid,
        security_paid,
        refunds_paid,
        status,
    );
    let document = create_entity(
        &state,
        SETTLEMENT_DOCUMENTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "kind": kind,
            "status": "issued",
            "body": document_body,
            "bodyHash": hash_token(&document_body),
            "totalVnd": i(&booking.payload, "totalVnd"),
            "paidVnd": paid,
            "securityDepositPaidVnd": security_paid,
            "refundedVnd": refunds_paid,
            "issuedBy": principal.user_id,
            "issuedAt": Utc::now(),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&document)))
}

async fn list_settlement_documents(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (_booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let items: Vec<_> = all(&state, SETTLEMENT_DOCUMENTS)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

// ---------------------------------------------------------------------------
// Commission statement + payouts (#67, #68)
// ---------------------------------------------------------------------------

async fn list_commissions(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let mut items: Vec<_> = all(&state, COMMISSIONS)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    Ok(ok(&request_id.0, items_view(&items)))
}

#[derive(Debug, Deserialize)]
struct StatementQuery {
    period: Option<String>,
}

async fn commission_statement_data(
    state: &AppState,
    organization_id: Uuid,
    period: &str,
) -> ApiResult<Value> {
    let items: Vec<_> = all(state, COMMISSIONS)
        .await?
        .into_iter()
        .filter(|entity| {
            entity.scope_id == Some(organization_id) && s(&entity.payload, "period") == Some(period)
        })
        .collect();
    let gross: i64 = items
        .iter()
        .filter(|entity| s(&entity.payload, "type") == Some("platform_commission"))
        .map(|entity| i(&entity.payload, "grossVnd"))
        .sum();
    let commission: i64 = items
        .iter()
        .filter(|entity| s(&entity.payload, "type") == Some("platform_commission"))
        .map(|entity| i(&entity.payload, "amountVnd"))
        .sum();
    let clawback: i64 = items
        .iter()
        .filter(|entity| s(&entity.payload, "type") == Some("clawback"))
        .map(|entity| -i(&entity.payload, "amountVnd"))
        .sum();
    let partner: i64 = items
        .iter()
        .map(|entity| i(&entity.payload, "partnerAmountVnd"))
        .sum();
    Ok(json!({
        "organizationId": organization_id,
        "period": period,
        "grossVnd": gross,
        "commissionVnd": commission,
        "clawbackVnd": clawback,
        "partnerVnd": partner,
        "netVnd": commission - clawback,
        "direction": "vendor_pays_platform_commission",
        "note": "Bảng đối soát hoa hồng: nhà cung cấp thanh toán hoa hồng cho nền tảng; tiền của cặp đôi đi thẳng cho nhà cung cấp, nền tảng không giữ tiền.",
        "items": items.iter().map(entity_view).collect::<Vec<_>>(),
    }))
}

async fn commission_statement(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Query(query): Query<StatementQuery>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let period = query
        .period
        .unwrap_or_else(|| Utc::now().format("%Y-%m").to_string());
    if NaiveDate::parse_from_str(&format!("{period}-01"), "%Y-%m-%d").is_err() {
        return Err(ApiError::validation(
            "period",
            "INVALID_VALUE",
            "Kỳ đối soát phải có định dạng YYYY-MM.",
        ));
    }
    Ok(ok(
        &request_id.0,
        commission_statement_data(&state, organization_id, &period).await?,
    ))
}

async fn create_payout(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_OWNER)?;
    require_fields(&body, &["period"])?;
    let period = s(&body, "period").unwrap_or_default().to_owned();
    if NaiveDate::parse_from_str(&format!("{period}-01"), "%Y-%m-%d").is_err() {
        return Err(ApiError::validation(
            "period",
            "INVALID_VALUE",
            "Kỳ đối soát phải có định dạng YYYY-MM.",
        ));
    }
    if all(&state, PAYOUTS).await?.iter().any(|entity| {
        entity.scope_id == Some(organization_id)
            && s(&entity.payload, "period") == Some(period.as_str())
    }) {
        return Err(ApiError::conflict(
            "PAYOUT_EXISTS",
            "Kỳ đối soát này đã có chứng từ chi trả.",
        ));
    }
    let statement = commission_statement_data(&state, organization_id, &period).await?;
    let payout = create_entity(
        &state,
        PAYOUTS,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "period": period,
            "status": "issued",
            "grossVnd": i(&statement, "grossVnd"),
            "commissionVnd": i(&statement, "commissionVnd"),
            "clawbackVnd": i(&statement, "clawbackVnd"),
            "partnerVnd": i(&statement, "partnerVnd"),
            "netVnd": i(&statement, "netVnd"),
            "amountVnd": i(&statement, "netVnd"),
            "direction": "vendor_pays_platform_commission",
            "note": "Chứng từ đối soát hoa hồng kỳ; nền tảng không giữ hoặc chuyển tiền của cặp đôi.",
            "issuedBy": principal.user_id,
            "issuedAt": Utc::now(),
        }),
    )
    .await?;
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "payout.issue",
        "payout",
        payout.id,
        json!({ "period": period, "netVnd": i(&statement, "netVnd") }),
    )
    .await;
    Ok(created(&request_id.0, entity_view(&payout)))
}

async fn list_payouts(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, organization_id, ORG_MANAGERS)?;
    let items: Vec<_> = all(&state, PAYOUTS)
        .await?
        .into_iter()
        .filter(|entity| entity.scope_id == Some(organization_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

// ---------------------------------------------------------------------------
// Disputes (#71)
// ---------------------------------------------------------------------------

async fn create_dispute(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (mut booking, party) = load_booking_party(&state, &principal, booking_id).await?;
    let organization_id = org_of(&booking)?;
    require_fields(&body, &["title", "description"])?;
    let dispute = create_entity(
        &state,
        DISPUTES,
        Some(organization_id),
        json!({
            "organizationId": organization_id,
            "bookingId": booking.id,
            "coupleUserId": booking.payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
            "title": s(&body, "title").unwrap_or_default(),
            "description": s(&body, "description").unwrap_or_default(),
            "evidenceUrls": body.get("evidenceUrls").cloned().unwrap_or_else(|| json!([])),
            "status": "open",
            "openedBy": principal.user_id,
            "openedByRole": match party {
                Party::Couple => "couple",
                Party::Vendor => "vendor",
                Party::Admin => "admin",
            },
            "resolution": null,
        }),
    )
    .await?;
    let current = s(&booking.payload, "status").unwrap_or_default().to_owned();
    if current != "disputed" {
        set(&mut booking.payload, "previousStatus", json!(current));
        set(&mut booking.payload, "status", json!("disputed"));
        append_history(
            &mut booking,
            "disputed",
            principal.user_id,
            s(&body, "title").unwrap_or_default(),
        );
        save_entity(&state, &booking).await?;
    }
    notify_org_managers(
        &state,
        organization_id,
        "dispute_opened",
        "Có tranh chấp booking mới cần xử lý kèm bằng chứng.",
    )
    .await;
    if let Some(couple_user_id) = uuid_of(&booking.payload, "coupleUserId") {
        notify_user(
            &state,
            couple_user_id,
            Some(organization_id),
            "dispute_opened",
            "Tranh chấp booking đã được ghi nhận; nền tảng sẽ phân xử dựa trên hợp đồng và bằng chứng.",
        )
        .await;
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "dispute.open",
        "dispute",
        dispute.id,
        json!({ "bookingId": booking_id }),
    )
    .await;
    Ok(created(&request_id.0, entity_view(&dispute)))
}

async fn list_booking_disputes(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(booking_id): Path<Uuid>,
) -> ApiResult<Response> {
    let (_booking, _party) = load_booking_party(&state, &principal, booking_id).await?;
    let items: Vec<_> = all(&state, DISPUTES)
        .await?
        .into_iter()
        .filter(|entity| uuid_of(&entity.payload, "bookingId") == Some(booking_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn admin_list_disputes(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut items = all(&state, DISPUTES).await?;
    items.sort_by_key(|entity| {
        (
            s(&entity.payload, "status") != Some("open"),
            std::cmp::Reverse(entity.created_at),
        )
    });
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn admin_resolve_dispute(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(dispute_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["resolution"])?;
    let mut dispute = get_entity(&state, DISPUTES, dispute_id).await?;
    if s(&dispute.payload, "status") != Some("open") {
        return Err(ApiError::conflict(
            "DISPUTE_ALREADY_RESOLVED",
            "Tranh chấp này đã được phân xử.",
        ));
    }
    let booking_id = uuid_of(&dispute.payload, "bookingId").ok_or_else(ApiError::not_found)?;
    let mut booking = get_entity(&state, BOOKINGS, booking_id).await?;
    let organization_id = org_of(&dispute)?;
    let refund_vnd = i(&body, "refundVnd");
    let mut refund_id = None;
    if refund_vnd > 0 {
        let refund = create_entity(
            &state,
            REFUNDS,
            Some(organization_id),
            json!({
                "organizationId": organization_id,
                "bookingId": booking.id,
                "coupleUserId": booking.payload.get("coupleUserId").cloned().unwrap_or(Value::Null),
                "status": "approved",
                "mode": "refund",
                "reason": s(&body, "resolution").unwrap_or_default(),
                "requestedBy": principal.user_id,
                "requesterRole": "admin",
                "amountVnd": refund_vnd,
                "refundAmountVnd": refund_vnd,
                "creditAmountVnd": refund_vnd,
                "cancelBooking": false,
                "approvedBy": principal.user_id,
                "approvedAt": Utc::now(),
            }),
        )
        .await?;
        refund_id = Some(refund.id);
    }
    set(&mut dispute.payload, "status", json!("resolved"));
    set(
        &mut dispute.payload,
        "resolution",
        json!(s(&body, "resolution").unwrap_or_default()),
    );
    set(&mut dispute.payload, "refundVnd", json!(refund_vnd));
    set(&mut dispute.payload, "refundId", json!(refund_id));
    set(&mut dispute.payload, "resolvedBy", json!(principal.user_id));
    set(&mut dispute.payload, "resolvedAt", json!(Utc::now()));
    let dispute = save_entity(&state, &dispute).await?;
    if s(&booking.payload, "status") == Some("disputed") {
        let previous = s(&booking.payload, "previousStatus")
            .unwrap_or("confirmed")
            .to_owned();
        set(&mut booking.payload, "status", json!(previous));
        append_history(
            &mut booking,
            &previous,
            principal.user_id,
            "Tranh chấp đã được nền tảng phân xử.",
        );
        save_entity(&state, &booking).await?;
    }
    audit_booking(
        &state,
        Some(organization_id),
        principal.user_id,
        "dispute.resolve",
        "dispute",
        dispute.id,
        json!({ "refundVnd": refund_vnd }),
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&dispute)))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::memory_cache;
    use crate::config::AppConfig;
    use crate::store::{MemoryStore, SharedStore};
    use crate::{build_app, AppState};
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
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

    async fn register(app: &Router, email: &str, name: &str) -> (String, String) {
        let phone_suffix: u32 = email.bytes().fold(0_u32, |acc, byte| {
            acc.wrapping_mul(31).wrapping_add(u32::from(byte))
        }) % 10_000_000;
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/auth/register",
            None,
            Some(json!({
                "email": email,
                "phone": format!("090{phone_suffix:07}"),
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

    /// Event interval `days` ahead at fixed UTC hours (working-hours
    /// checks interpret times in UTC).
    fn at(days: i64, hour: u32) -> DateTime<Utc> {
        let date = (Utc::now() + Duration::days(days)).date_naive();
        DateTime::from_naive_utc_and_offset(date.and_hms_opt(hour, 0, 0).expect("valid time"), Utc)
    }

    struct Setup {
        app: Router,
        admin: String,
        owner: String,
        org_id: String,
        couple: String,
        project_id: String,
        quote_id: String,
        resource_id: String,
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
    }

    /// Public vendor + couple + project + resource + policy + RFQ +
    /// quote (unapproved), through the real router.
    async fn setup(prefix: &str, event_days: i64, quote_total: i64) -> Setup {
        let (app, store) = test_app();
        let admin = make_admin(&app, &store, &format!("admin-{prefix}@example.com")).await;
        let (owner, _) =
            register(&app, &format!("vendor-{prefix}@example.com"), "Studio Test").await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/organizations",
            Some(&owner),
            Some(json!({ "name": format!("Studio {prefix}"), "kind": "studio" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "create org: {body}");
        let org_id = body["data"]["organization"]["id"]
            .as_str()
            .expect("org id")
            .to_owned();
        let (status, body) = call(
            &app,
            "PUT",
            &format!("/api/v1/organizations/{org_id}/vendor-profile"),
            Some(&owner),
            Some(json!({
                "name": format!("Studio {prefix}"),
                "slug": format!("studio-{prefix}"),
                "intro": "Giới thiệu",
                "description": "Mô tả",
                "address": "1 Đường Thử",
                "province": "Hà Nội",
                "district": "Cầu Giấy",
                "serviceAreas": ["Hà Nội"],
                "categories": ["studio"],
                "styles": ["hàn quốc"],
                "openingHours": "08:00-22:00",
                "cancellationSummary": "Hoàn theo bậc",
                "portfolio": [{ "url": "https://example.com/a.jpg", "caption": "Ảnh" }],
                "availabilityEnabled": true,
                "priceFromVnd": 10_000_000,
                "submitForVerification": true,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "put profile: {body}");
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/organizations/{org_id}/verification"),
            Some(&admin),
            Some(json!({ "status": "verified", "note": "Đã kiểm tra" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "verify: {body}");
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/vendor-profile/publish"),
            Some(&owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "publish: {body}");

        // Policy with bank account for VietQR; other numbers stay the
        // assumed defaults merged underneath.
        let (status, body) = call(
            &app,
            "PUT",
            &format!("/api/v1/organizations/{org_id}/booking-policy"),
            Some(&owner),
            Some(json!({
                "bankBin": "970436",
                "bankAccountNo": "123456789",
                "bankAccountName": "STUDIO TEST",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "policy: {body}");
        assert_eq!(body["data"]["depositPercent"], 30);
        assert_eq!(body["data"]["assumedDefaults"], false);

        let working = json!({
            "mon": [{ "start": "08:00", "end": "22:00" }],
            "tue": [{ "start": "08:00", "end": "22:00" }],
            "wed": [{ "start": "08:00", "end": "22:00" }],
            "thu": [{ "start": "08:00", "end": "22:00" }],
            "fri": [{ "start": "08:00", "end": "22:00" }],
            "sat": [{ "start": "08:00", "end": "22:00" }],
            "sun": [{ "start": "08:00", "end": "22:00" }],
        });
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/resources"),
            Some(&owner),
            Some(json!({
                "name": "Sảnh chính",
                "kind": "hall",
                "capacity": 300,
                "bufferBeforeMinutes": 60,
                "bufferAfterMinutes": 60,
                "workingHours": working,
                "active": true,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "resource: {body}");
        let resource_id = body["data"]["id"].as_str().expect("resource id").to_owned();

        let (couple, _couple_id) =
            register(&app, &format!("couple-{prefix}@example.com"), "Cặp Đôi").await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/wedding-projects",
            Some(&couple),
            Some(json!({
                "title": "Đám cưới thử",
                "groomName": "An",
                "brideName": "Bình",
                "weddingDate": at(event_days, 10).format("%Y-%m-%d").to_string(),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "project: {body}");
        let project_id = body["data"]["id"].as_str().expect("project id").to_owned();

        let starts_at = at(event_days, 10);
        let ends_at = at(event_days, 12);
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/quote-requests",
            Some(&couple),
            Some(json!({
                "weddingProjectId": project_id,
                "vendorOrganizationIds": [org_id],
                "category": "studio",
                "eventDate": starts_at.format("%Y-%m-%d").to_string(),
                "province": "Hà Nội",
                "guestCount": 200,
                "budgetMinVnd": 10_000_000,
                "budgetMaxVnd": 200_000_000,
                "needs": "Chụp + sảnh",
                "sharePhone": false,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "rfq: {body}");
        let lead_id = body["data"]["leads"][0]["id"]
            .as_str()
            .expect("lead id")
            .to_owned();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/leads/{lead_id}/quotes"),
            Some(&owner),
            Some(json!({
                "validUntil": at(30, 0).format("%Y-%m-%d").to_string(),
                "lineItems": [
                    { "label": "Gói cưới trọn", "quantity": 1, "unitPriceVnd": quote_total },
                ],
                "vatIncluded": true,
                "vatRatePercent": 8,
                "terms": "Cọc 30%",
                "excludes": [],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "quote: {body}");
        let quote_id = body["data"]["id"].as_str().expect("quote id").to_owned();
        assert_eq!(body["data"]["totalVnd"], quote_total);

        Setup {
            app,
            admin,
            owner,
            org_id,
            couple,
            project_id,
            quote_id,
            resource_id,
            starts_at,
            ends_at,
        }
    }

    async fn approve(setup: &Setup, quote_id: &str) {
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/quotes/{quote_id}/approve"),
            Some(&setup.couple),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "approve quote: {body}");
        assert_eq!(body["data"]["status"], "approved");
    }

    async fn tracking_status(setup: &Setup) -> String {
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!(
                "/api/v1/wedding-projects/{}/vendor-trackings",
                setup.project_id
            ),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "trackings: {body}");
        body["data"][0]["status"]
            .as_str()
            .expect("tracking status")
            .to_owned()
    }

    #[test]
    fn refund_tier_boundaries() {
        let policy = default_policy(Uuid::new_v4());
        let tiers = arr(&policy, "cancellationTiers");
        for (days, expected) in [
            (200, 100.0),
            (91, 100.0),
            (90, 80.0),
            (61, 80.0),
            (60, 50.0),
            (31, 50.0),
            (30, 30.0),
            (15, 30.0),
            (14, 10.0),
            (8, 10.0),
            (7, 0.0),
            (0, 0.0),
            (-3, 0.0),
        ] {
            assert_eq!(
                refund_percent_for_days(tiers, days),
                expected,
                "days_before={days}"
            );
        }
    }

    #[test]
    fn vietqr_crc_and_structure() {
        // Known CRC16-CCITT check value.
        assert_eq!(crc16_ccitt(b"123456789"), 0x29B1);
        let payload = vietqr_payload(
            "970436",
            "123456789",
            "STUDIO TEST",
            25_500_000,
            "WHAB12CD34",
        );
        assert!(payload.starts_with("000201010212"), "{payload}");
        assert!(payload.contains("A000000727"), "{payload}");
        assert!(payload.contains("970436"), "{payload}");
        assert!(payload.contains("123456789"), "{payload}");
        assert!(payload.contains("QRIBFTTA"), "{payload}");
        assert!(payload.contains("5303704"), "{payload}");
        assert!(payload.contains("25500000"), "{payload}");
        assert!(payload.contains("5802VN"), "{payload}");
        assert!(payload.contains("WHAB12CD34"), "{payload}");
        // Trailing CRC recomputes over everything before it.
        let (body, crc_hex) = payload.split_at(payload.len() - 4);
        assert!(body.ends_with("6304"), "{payload}");
        assert_eq!(
            format!("{:04X}", crc16_ccitt(body.as_bytes())),
            crc_hex,
            "crc suffix"
        );
    }

    #[test]
    fn state_machine_rejects_illegal_jumps() {
        assert!(transition_allowed("deposit_pending", "confirmed"));
        assert!(transition_allowed("confirmed", "in_progress"));
        assert!(!transition_allowed("deposit_pending", "completed"));
        assert!(!transition_allowed("cancelled", "confirmed"));
        assert!(!transition_allowed("completed", "cancelled"));
        assert!(!transition_allowed("no_show", "in_progress"));
    }

    #[tokio::test]
    async fn holds_overlap_buffer_blackout_working_hours_concurrent_expiry_waitlist() {
        let setup = setup("holds", 30, 50_000_000).await;
        let app = &setup.app;
        let hold_body = |resource: &str, start: DateTime<Utc>, end: DateTime<Utc>| {
            json!({
                "organizationId": setup.org_id,
                "resourceId": resource,
                "startsAt": start.to_rfc3339(),
                "endsAt": end.to_rfc3339(),
                "weddingProjectId": setup.project_id,
            })
        };

        // Baseline hold 10:00-12:00 with 60-minute buffers both sides.
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/holds",
            Some(&setup.couple),
            Some(hold_body(&setup.resource_id, at(10, 10), at(10, 12))),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "hold: {body}");
        let hold_id = body["data"]["id"].as_str().expect("hold id").to_owned();
        assert!(
            body["data"]["remainingSeconds"]
                .as_i64()
                .expect("remaining")
                > 0
        );

        // Direct overlap and buffer-only overlap both conflict.
        for (start, end, label) in [
            (at(10, 11), at(10, 13), "overlap"),
            (at(10, 12) + Duration::minutes(30), at(10, 14), "buffer"),
        ] {
            let (status, body) = call(
                app,
                "POST",
                "/api/v1/holds",
                Some(&setup.couple),
                Some(hold_body(&setup.resource_id, start, end)),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "{label}: {body}");
            assert_eq!(body["error"]["code"], "RESOURCE_UNAVAILABLE");
        }
        // Outside working hours (ends 23:00, closes 22:00).
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/holds",
            Some(&setup.couple),
            Some(hold_body(&setup.resource_id, at(10, 21), at(10, 23))),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "working hours: {body}");

        // Blackout blocks its day.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/blackout-periods", setup.org_id),
            Some(&setup.owner),
            Some(json!({
                "resourceId": setup.resource_id,
                "startsAt": at(11, 0).to_rfc3339(),
                "endsAt": at(12, 0).to_rfc3339(),
                "reason": "Bảo trì sảnh",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "blackout: {body}");
        let (status, _) = call(
            app,
            "POST",
            "/api/v1/holds",
            Some(&setup.couple),
            Some(hold_body(&setup.resource_id, at(11, 10), at(11, 12))),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "blackout hold");

        // Availability reports the reservation conflict.
        let (status, body) = call(
            app,
            "GET",
            &format!(
                "/api/v1/organizations/{}/availability?resourceId={}&from={}&to={}",
                setup.org_id,
                setup.resource_id,
                at(10, 10).to_rfc3339(),
                at(10, 12).to_rfc3339()
            ),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "availability: {body}");
        assert_eq!(body["data"]["available"], false);
        assert_eq!(body["data"]["conflicts"][0]["type"], "reservation");

        // Extend once (policy max 1), second extend conflicts.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/holds/{hold_id}/extend"),
            Some(&setup.couple),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "extend: {body}");
        assert_eq!(body["data"]["extensions"], 1);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/holds/{hold_id}/extend"),
            Some(&setup.couple),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "extend limit: {body}");
        assert_eq!(body["error"]["code"], "HOLD_EXTEND_LIMIT");

        // Concurrent holds on a fresh resource: exactly one wins (#55).
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/resources", setup.org_id),
            Some(&setup.owner),
            Some(json!({ "name": "Phòng chụp", "kind": "studio_room", "active": true })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "resource2: {body}");
        let resource2 = body["data"]["id"].as_str().expect("resource2").to_owned();
        let body_a = hold_body(&resource2, at(13, 10), at(13, 12));
        let body_b = body_a.clone();
        let (first, second) = tokio::join!(
            call(
                app,
                "POST",
                "/api/v1/holds",
                Some(&setup.couple),
                Some(body_a)
            ),
            call(
                app,
                "POST",
                "/api/v1/holds",
                Some(&setup.couple),
                Some(body_b)
            ),
        );
        let mut statuses = vec![first.0, second.0];
        statuses.sort();
        assert_eq!(
            statuses,
            vec![StatusCode::CREATED, StatusCode::CONFLICT],
            "concurrent holds: {first:?} {second:?}"
        );

        // Expiry releases the slot and notifies the waitlist (#54, #69).
        let (status, _) = call(
            app,
            "PUT",
            &format!("/api/v1/organizations/{}/booking-policy", setup.org_id),
            Some(&setup.owner),
            Some(json!({ "holdMinutes": 0 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/holds",
            Some(&setup.couple),
            Some(hold_body(&resource2, at(14, 10), at(14, 12))),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "short hold: {body}");
        let short_hold = body["data"]["id"].as_str().expect("short hold").to_owned();
        let (waiter, _) = register(app, "waiter-holds@example.com", "Người Chờ").await;
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/waitlist-entries",
            Some(&waiter),
            Some(json!({
                "organizationId": setup.org_id,
                "resourceId": resource2,
                "desiredStartsAt": at(14, 10).to_rfc3339(),
                "desiredEndsAt": at(14, 12).to_rfc3339(),
                "note": "Chờ sảnh trống",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "waitlist: {body}");
        // Access lazily expires the hold.
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/holds/{short_hold}"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "expired hold: {body}");
        assert_eq!(body["data"]["status"], "expired");
        assert_eq!(body["data"]["remainingSeconds"], 0);
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/organizations/{}/waitlist-entries", setup.org_id),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "org waitlist: {body}");
        assert_eq!(body["data"]["items"][0]["status"], "notified");
        // Slot is free again.
        let (status, body) = call(
            app,
            "GET",
            &format!(
                "/api/v1/organizations/{}/availability?resourceId={}&from={}&to={}",
                setup.org_id,
                resource2,
                at(14, 10).to_rfc3339(),
                at(14, 12).to_rfc3339()
            ),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["available"], true, "{body}");
    }

    #[tokio::test]
    async fn full_flow_quote_booking_deposit_contract_complete_review() {
        let setup = setup("full", 120, 100_000_000).await;
        let app = &setup.app;

        // Quote versioning (#58): v2 supersedes v1, then approve v2.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/quotes/{}/versions", setup.quote_id),
            Some(&setup.owner),
            Some(json!({
                "lineItems": [
                    { "label": "Gói cưới trọn", "quantity": 1, "unitPriceVnd": 90_000_000 },
                ],
                "vatIncluded": true,
                "vatRatePercent": 8,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "quote v2: {body}");
        assert_eq!(body["data"]["version"], 2);
        assert_eq!(body["data"]["totalVnd"], 90_000_000);
        let quote_id = body["data"]["id"].as_str().expect("quote v2 id").to_owned();
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/quotes/{quote_id}/versions"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "versions: {body}");
        assert_eq!(body["data"]["items"][0]["status"], "superseded");
        assert_eq!(body["data"]["items"][1]["status"], "active");
        approve(&setup, &quote_id).await;
        assert_eq!(tracking_status(&setup).await, "quoted");

        // Coupon 10% capped at 5,000,000, vendor-funded.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/coupons", setup.org_id),
            Some(&setup.owner),
            Some(json!({
                "code": "FULL10",
                "title": "Giảm 10%",
                "discountType": "percent",
                "discountValue": 10,
                "maxDiscountVnd": 5_000_000,
                "costBearer": "vendor",
                "active": true,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "coupon: {body}");

        // Hold then booking converting it.
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/holds",
            Some(&setup.couple),
            Some(json!({
                "organizationId": setup.org_id,
                "resourceId": setup.resource_id,
                "startsAt": setup.starts_at.to_rfc3339(),
                "endsAt": setup.ends_at.to_rfc3339(),
                "weddingProjectId": setup.project_id,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "hold: {body}");
        let hold_id = body["data"]["id"].as_str().expect("hold id").to_owned();

        let (status, body) = call(
            app,
            "POST",
            "/api/v1/bookings",
            Some(&setup.couple),
            Some(json!({
                "quoteId": quote_id,
                "holdId": hold_id,
                "weddingProjectId": setup.project_id,
                "startsAt": setup.starts_at.to_rfc3339(),
                "endsAt": setup.ends_at.to_rfc3339(),
                "location": "Sảnh chính",
                "couponCode": "FULL10",
                "items": [{
                    "name": "Sảnh + chụp",
                    "quantity": 1,
                    "unitPriceVnd": 90_000_000,
                    "resourceId": setup.resource_id,
                    "startsAt": setup.starts_at.to_rfc3339(),
                    "endsAt": setup.ends_at.to_rfc3339(),
                }],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "booking: {body}");
        let booking = body["data"].clone();
        let booking_id = booking["id"].as_str().expect("booking id").to_owned();
        assert_eq!(booking["status"], "held");
        assert_eq!(booking["grossTotalVnd"], 90_000_000);
        assert_eq!(booking["discountVnd"], 5_000_000);
        assert_eq!(booking["totalVnd"], 85_000_000);
        assert_eq!(tracking_status(&setup).await, "booked");

        // Auto schedule: deposit 30% / prepay 50% / remaining 20%.
        let receivables = booking["receivables"]
            .as_array()
            .expect("receivables")
            .clone();
        assert_eq!(receivables.len(), 3, "{booking}");
        let by_kind = |kind: &str| {
            receivables
                .iter()
                .find(|item| item["kind"] == kind)
                .expect("receivable kind")
                .clone()
        };
        let deposit = by_kind("deposit");
        assert_eq!(deposit["amountVnd"], 25_500_000);
        assert_eq!(by_kind("prepayment")["amountVnd"], 42_500_000);
        assert_eq!(by_kind("remaining")["amountVnd"], 17_000_000);
        let deposit_id = deposit["id"].as_str().expect("deposit id").to_owned();
        let deposit_code = deposit["reconciliationCode"]
            .as_str()
            .expect("code")
            .to_owned();
        assert!(deposit_code.starts_with("WH") && deposit_code.len() == 10);

        // Schedule is locked once a payment exists; check after paying.
        // VietQR for the deposit.
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/receivables/{deposit_id}/vietqr"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "vietqr: {body}");
        assert_eq!(body["data"]["amountVnd"], 25_500_000);
        assert_eq!(body["data"]["reconciliationCode"], deposit_code);
        let payload = body["data"]["payload"].as_str().expect("payload");
        assert!(payload.contains(&deposit_code), "{payload}");
        let (qr_body, qr_crc) = payload.split_at(payload.len() - 4);
        assert_eq!(format!("{:04X}", crc16_ccitt(qr_body.as_bytes())), qr_crc);

        // Illegal transition from held.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/transition"),
            Some(&setup.owner),
            Some(json!({ "to": "completed" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "illegal: {body}");
        assert_eq!(body["error"]["code"], "INVALID_TRANSITION");

        // Bank reconciliation: amount mismatch -> queue, dedupe by
        // bankRef, no-code -> queue, exact match -> confirmed (#62).
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/bank-transactions", setup.org_id),
            Some(&setup.owner),
            Some(json!({
                "amountVnd": 1_000_000,
                "content": format!("chuyen tien {deposit_code}"),
                "bankRef": "TX-MISMATCH-1",
                "occurredAt": Utc::now().to_rfc3339(),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "mismatch tx: {body}");
        assert_eq!(body["data"]["status"], "unmatched");
        assert_eq!(
            body["data"]["reconciliationCase"]["reason"],
            "amount_mismatch"
        );
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/bank-transactions", setup.org_id),
            Some(&setup.owner),
            Some(json!({
                "amountVnd": 1_000_000,
                "content": format!("chuyen tien {deposit_code}"),
                "bankRef": "TX-MISMATCH-1",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "dedupe: {body}");
        assert_eq!(body["data"]["duplicate"], true);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/bank-transactions", setup.org_id),
            Some(&setup.owner),
            Some(json!({
                "amountVnd": 500_000,
                "content": "tien mung cuoi",
                "bankRef": "TX-NOCODE-1",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "no-code tx: {body}");
        assert_eq!(
            body["data"]["reconciliationCase"]["reason"],
            "no_reconciliation_code"
        );
        let (status, body) = call(
            app,
            "GET",
            &format!(
                "/api/v1/organizations/{}/reconciliation-cases",
                setup.org_id
            ),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["items"].as_array().expect("cases").len(), 2);

        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/bank-transactions", setup.org_id),
            Some(&setup.owner),
            Some(json!({
                "amountVnd": 25_500_000,
                "content": format!("dat coc {deposit_code}"),
                "bankRef": "TX-DEPOSIT-1",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "deposit tx: {body}");
        assert_eq!(body["data"]["status"], "matched");
        assert_eq!(body["data"]["receivable"]["status"], "paid");
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/bookings/{booking_id}"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["status"], "confirmed", "auto-confirm: {body}");
        assert_eq!(body["data"]["paymentSummary"]["paidVnd"], 25_500_000);

        // Manual payment requires evidence; schedule now locked.
        let prepay_id = by_kind("prepayment")["id"]
            .as_str()
            .expect("prepay id")
            .to_owned();
        let (status, _) = call(
            app,
            "POST",
            &format!("/api/v1/receivables/{prepay_id}/manual-payments"),
            Some(&setup.owner),
            Some(json!({ "amountVnd": 1000, "method": "cash" })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "evidence required"
        );
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/payment-schedule"),
            Some(&setup.owner),
            Some(json!({ "items": [
                { "kind": "deposit", "amountVnd": 1, "dueAt": Utc::now().to_rfc3339(), "label": "x" }
            ] })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "schedule locked: {body}");

        // Contract: create, OTP-sign both sides, appendix immutability.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/contract"),
            Some(&setup.owner),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "contract: {body}");
        let contract_id = body["data"]["id"].as_str().expect("contract id").to_owned();
        let contract_hash = body["data"]["bodyHash"].as_str().expect("hash").to_owned();
        let contract_body = body["data"]["body"].as_str().expect("body").to_owned();
        assert!(contract_body.contains("không giữ tiền"), "{contract_body}");
        for (token, name) in [(&setup.couple, "An Bình"), (&setup.owner, "Studio Test")] {
            let (status, body) = call(
                app,
                "POST",
                &format!("/api/v1/contracts/{contract_id}/otp"),
                Some(token),
                Some(json!({})),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "otp: {body}");
            let otp = body["data"]["devOtp"].as_str().expect("dev otp").to_owned();
            let (status, body) = call(
                app,
                "POST",
                &format!("/api/v1/contracts/{contract_id}/sign"),
                Some(token),
                Some(json!({ "otp": otp, "signerName": name, "agree": true })),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "sign: {body}");
        }
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/contracts/{contract_id}"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["status"], "signed");
        assert_eq!(
            body["data"]["signatures"].as_array().expect("sigs").len(),
            2
        );
        assert_ne!(
            body["data"]["viewLog"].as_array().expect("views").len(),
            0,
            "view log recorded"
        );
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/contracts/{contract_id}/appendices"),
            Some(&setup.owner),
            Some(json!({ "note": "Thêm 2 bàn dự phòng", "changes": { "extraTables": 2 } })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "appendix: {body}");
        assert_eq!(body["data"]["version"], 2);
        assert_eq!(body["data"]["parentId"], contract_id);
        // Signed original is byte-identical.
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/contracts/{contract_id}"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["body"], contract_body);
        assert_eq!(body["data"]["bodyHash"], contract_hash);
        assert_eq!(body["data"]["status"], "signed");

        // Invoices: deposit receipt-only, prepayment VAT, adjustment.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/invoices"),
            Some(&setup.owner),
            Some(json!({ "receivableId": deposit_id, "buyerName": "An Bình" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "invoice deposit: {body}");
        assert_eq!(body["data"]["kind"], "receipt_only");
        assert!(body["data"]["number"]
            .as_str()
            .expect("number")
            .starts_with("WH-"));
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/invoices"),
            Some(&setup.owner),
            Some(json!({ "receivableId": prepay_id, "buyerName": "An Bình" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "invoice prepay: {body}");
        assert_eq!(body["data"]["kind"], "vat_invoice");
        let invoice_id = body["data"]["id"].as_str().expect("invoice id").to_owned();
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/invoices/{invoice_id}/adjust"),
            Some(&setup.owner),
            Some(json!({ "reason": "Sai tên người mua", "amountVnd": 42_500_000 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "adjust: {body}");
        assert_eq!(body["data"]["kind"], "adjustment");
        assert_eq!(body["data"]["adjustsInvoiceId"], invoice_id);

        // Onsite extra confirmed by the couple adds a receivable.
        let (status, _) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/transition"),
            Some(&setup.owner),
            Some(json!({ "to": "in_progress" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/onsite-extras"),
            Some(&setup.owner),
            Some(json!({ "name": "Bàn thêm", "quantity": 2, "unitPriceVnd": 1_000_000 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "extra: {body}");
        let extra_id = body["data"]["id"].as_str().expect("extra id").to_owned();
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/onsite-extras/{extra_id}/confirm"),
            Some(&setup.couple),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "confirm extra: {body}");
        assert_eq!(body["data"]["status"], "confirmed");

        // Dispute opens and admin resolution restores prior status.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/disputes"),
            Some(&setup.couple),
            Some(json!({
                "title": "Chậm giờ chụp",
                "description": "Ekip đến muộn 30 phút",
                "evidenceUrls": ["https://example.com/evidence.jpg"],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "dispute: {body}");
        let dispute_id = body["data"]["id"].as_str().expect("dispute id").to_owned();
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/admin/disputes/{dispute_id}/resolve"),
            Some(&setup.admin),
            Some(json!({ "resolution": "Nhà cung cấp xin lỗi, không bồi thường thêm" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "resolve dispute: {body}");
        assert_eq!(body["data"]["status"], "resolved");

        // Complete -> commission, review gate opens (#42), tracking done.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/complete"),
            Some(&setup.owner),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "complete: {body}");
        assert_eq!(body["data"]["status"], "completed");
        assert_eq!(body["data"]["totalVnd"], 87_000_000);
        assert_eq!(tracking_status(&setup).await, "done");
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/accept"),
            Some(&setup.couple),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "accept: {body}");
        assert!(body["data"]["acceptedAt"].is_string());
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/review"),
            Some(&setup.couple),
            Some(json!({ "rating": 5, "body": "Studio rất tận tâm" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "review after complete: {body}");

        // Commission 5% of 87,000,000 (vendor-funded coupon: no deduction).
        let period = Utc::now().format("%Y-%m").to_string();
        let (status, body) = call(
            app,
            "GET",
            &format!(
                "/api/v1/organizations/{}/commission-statement?period={period}",
                setup.org_id
            ),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "statement: {body}");
        assert_eq!(body["data"]["grossVnd"], 87_000_000);
        assert_eq!(body["data"]["commissionVnd"], 4_350_000);
        assert_eq!(body["data"]["netVnd"], 4_350_000);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/organizations/{}/payouts", setup.org_id),
            Some(&setup.owner),
            Some(json!({ "period": period })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "payout: {body}");
        assert_eq!(body["data"]["netVnd"], 4_350_000);
        assert_eq!(body["data"]["direction"], "vendor_pays_platform_commission");

        // Settlement liquidation + ledger (owner only).
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/settlement-documents"),
            Some(&setup.owner),
            Some(json!({ "kind": "liquidation" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "liquidation: {body}");
        assert_eq!(body["data"]["paidVnd"], 25_500_000);
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/organizations/{}/ledger-entries", setup.org_id),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "ledger: {body}");
        assert_eq!(body["data"]["balanceVnd"], 25_500_000 - 4_350_000);

        // Cross-tenant / other-couple isolation.
        let (other_couple, _) = register(app, "other-full@example.com", "Người Ngoài").await;
        let (status, _) = call(
            app,
            "GET",
            &format!("/api/v1/bookings/{booking_id}"),
            Some(&other_couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "other couple booking");
        let (other_vendor, _) = register(app, "vendor2-full@example.com", "Vendor Hai").await;
        let (status, _) = call(
            app,
            "GET",
            &format!("/api/v1/organizations/{}/resources", setup.org_id),
            Some(&other_vendor),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "other vendor resources");
        let (status, _) = call(
            app,
            "GET",
            &format!("/api/v1/bookings/{booking_id}"),
            Some(&other_vendor),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "other vendor booking");
    }

    #[tokio::test]
    async fn reschedule_then_cancel_refund_waitlist_and_release() {
        let setup = setup("cancel", 40, 100_000_000).await;
        let app = &setup.app;
        approve(&setup, &setup.quote_id).await;
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/bookings",
            Some(&setup.couple),
            Some(json!({
                "quoteId": setup.quote_id,
                "weddingProjectId": setup.project_id,
                "startsAt": setup.starts_at.to_rfc3339(),
                "endsAt": setup.ends_at.to_rfc3339(),
                "assetDepositVnd": 10_000_000,
                "items": [{
                    "name": "Sảnh",
                    "quantity": 1,
                    "unitPriceVnd": 100_000_000,
                    "resourceId": setup.resource_id,
                    "startsAt": setup.starts_at.to_rfc3339(),
                    "endsAt": setup.ends_at.to_rfc3339(),
                }],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "booking: {body}");
        let booking_id = body["data"]["id"].as_str().expect("booking id").to_owned();
        let receivables = body["data"]["receivables"]
            .as_array()
            .expect("receivables")
            .clone();
        assert_eq!(receivables.len(), 4, "incl. security deposit: {body}");
        let deposit_id = receivables
            .iter()
            .find(|item| item["kind"] == "deposit")
            .expect("deposit")["id"]
            .as_str()
            .expect("deposit id")
            .to_owned();
        // Pay deposit manually with evidence -> confirmed.
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/receivables/{deposit_id}/manual-payments"),
            Some(&setup.owner),
            Some(json!({
                "amountVnd": 30_000_000,
                "method": "bank_transfer",
                "evidenceNote": "Sao kê ngân hàng ngày hôm nay, mã FT123",
                "payerName": "An",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "manual pay: {body}");
        assert_eq!(body["data"]["status"], "paid");

        // Reschedule +7 days; vendor decides with seasonal diff.
        let new_start = setup.starts_at + Duration::days(7);
        let new_end = setup.ends_at + Duration::days(7);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/reschedule-requests"),
            Some(&setup.couple),
            Some(json!({
                "newStartsAt": new_start.to_rfc3339(),
                "newEndsAt": new_end.to_rfc3339(),
                "reason": "Gia đình đổi ngày",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "reschedule req: {body}");
        let change_id = body["data"]["id"].as_str().expect("change id").to_owned();
        assert_eq!(
            body["data"]["freeReschedule"], false,
            "40 days < 60 assumed"
        );
        // Requester cannot decide their own request.
        let (status, _) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/change-requests/{change_id}/decide"),
            Some(&setup.couple),
            Some(json!({ "decision": "approve" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/change-requests/{change_id}/decide"),
            Some(&setup.owner),
            Some(json!({ "decision": "approve", "seasonalPriceDiffVnd": 5_000_000, "feeVnd": 0 })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "reschedule decide: {body}");
        assert_eq!(body["data"]["booking"]["totalVnd"], 105_000_000);
        assert_eq!(
            parse_datetime(body["data"]["booking"]["startsAt"].as_str()),
            Some(new_start)
        );
        // Old slot free, new slot occupied.
        for (start, end, available) in [
            (setup.starts_at, setup.ends_at, true),
            (new_start, new_end, false),
        ] {
            let (status, body) = call(
                app,
                "GET",
                &format!(
                    "/api/v1/organizations/{}/availability?resourceId={}&from={}&to={}",
                    setup.org_id,
                    setup.resource_id,
                    start.to_rfc3339(),
                    end.to_rfc3339()
                ),
                Some(&setup.couple),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["data"]["available"], available, "{body}");
        }

        // Waitlist on the new slot, then cancel: ~47 days before ->
        // 50% tier on (30,000,000 paid - 10,000,000 incurred) = 10,000,000.
        let (waiter, _) = register(app, "waiter-cancel@example.com", "Người Chờ").await;
        let (status, _) = call(
            app,
            "POST",
            "/api/v1/waitlist-entries",
            Some(&waiter),
            Some(json!({
                "organizationId": setup.org_id,
                "resourceId": setup.resource_id,
                "desiredStartsAt": new_start.to_rfc3339(),
                "desiredEndsAt": new_end.to_rfc3339(),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/cancel-requests"),
            Some(&setup.couple),
            Some(json!({
                "reason": "Hoãn cưới",
                "incurredCostsVnd": 10_000_000,
                "evidenceNote": "Hoa đã đặt có hóa đơn",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "cancel req: {body}");
        assert_eq!(body["data"]["calculation"]["refundPercent"], 50.0);
        assert_eq!(body["data"]["calculation"]["refundAmountVnd"], 10_000_000);
        assert_eq!(body["data"]["calculation"]["creditAmountVnd"], 10_000_000);
        let cancel_change = body["data"]["id"].as_str().expect("change id").to_owned();
        let refund_id = body["data"]["refund"]["id"]
            .as_str()
            .expect("refund id")
            .to_owned();
        // Booking not yet cancelled.
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/bookings/{booking_id}"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["status"], "confirmed");
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/change-requests/{cancel_change}/decide"),
            Some(&setup.owner),
            Some(json!({ "decision": "approve", "mode": "refund" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "cancel decide: {body}");
        assert_eq!(body["data"]["booking"]["status"], "cancelled");
        // Waitlist notified, slot released.
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/organizations/{}/waitlist-entries", setup.org_id),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["items"][0]["status"], "notified");
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/holds",
            Some(&waiter),
            Some(json!({
                "organizationId": setup.org_id,
                "resourceId": setup.resource_id,
                "startsAt": new_start.to_rfc3339(),
                "endsAt": new_end.to_rfc3339(),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "hold freed slot: {body}");
        // Refund approved -> vendor pays -> ledger negative.
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/refunds/{refund_id}"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["status"], "approved");
        let (status, body) = call(
            app,
            "POST",
            &format!("/api/v1/refunds/{refund_id}/pay"),
            Some(&setup.owner),
            Some(json!({ "bankRef": "FT-REFUND-1" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "pay refund: {body}");
        assert_eq!(body["data"]["status"], "paid");
        let (status, body) = call(
            app,
            "GET",
            &format!("/api/v1/organizations/{}/ledger-entries", setup.org_id),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["balanceVnd"], 30_000_000 - 10_000_000);
    }

    #[tokio::test]
    async fn four_eyes_refund_and_commission_clawback() {
        let (app, store) = test_app();
        let admin = make_admin(&app, &store, "admin-eyes@example.com").await;
        let (owner, _owner_id) = register(&app, "vendor-eyes@example.com", "Vendor").await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/organizations",
            Some(&owner),
            Some(json!({ "name": "Studio Eyes", "kind": "studio" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let org_id = body["data"]["organization"]["id"]
            .as_str()
            .expect("org id")
            .to_owned();
        let org_uuid = Uuid::parse_str(&org_id).expect("org uuid");
        let (_couple, couple_id) = register(&app, "couple-eyes@example.com", "Cặp Đôi").await;
        let couple_uuid = Uuid::parse_str(&couple_id).expect("couple uuid");

        // Seed a completed booking with paid deposit + accrued
        // commission directly (the API flow is covered above).
        let booking_id = Uuid::new_v4();
        let now = Utc::now();
        store
            .put_marketplace_entity(MarketplaceEntity {
                kind: BOOKINGS.to_owned(),
                id: booking_id,
                scope_id: Some(org_uuid),
                payload: json!({
                    "organizationId": org_uuid,
                    "coupleUserId": couple_uuid,
                    "weddingProjectId": null,
                    "vendorName": "Studio Eyes",
                    "status": "completed",
                    "startsAt": at(100, 10),
                    "endsAt": at(100, 12),
                    "items": [],
                    "extras": [],
                    "history": [],
                    "totalVnd": 100_000_000,
                    "discountVnd": 0,
                    "policySnapshot": default_policy(org_uuid),
                }),
                created_at: now,
                updated_at: now,
            })
            .await
            .expect("seed booking");
        store
            .put_marketplace_entity(MarketplaceEntity {
                kind: RECEIVABLES.to_owned(),
                id: Uuid::new_v4(),
                scope_id: Some(org_uuid),
                payload: json!({
                    "organizationId": org_uuid,
                    "bookingId": booking_id,
                    "coupleUserId": couple_uuid,
                    "kind": "deposit",
                    "label": "Đặt cọc",
                    "amountVnd": 10_000_000,
                    "paidVnd": 10_000_000,
                    "status": "paid",
                    "dueAt": now,
                    "reconciliationCode": "WHSEED0001",
                    "payments": [],
                }),
                created_at: now,
                updated_at: now,
            })
            .await
            .expect("seed receivable");
        store
            .put_marketplace_entity(MarketplaceEntity {
                kind: COMMISSIONS.to_owned(),
                id: Uuid::new_v4(),
                scope_id: Some(org_uuid),
                payload: json!({
                    "organizationId": org_uuid,
                    "bookingId": booking_id,
                    "type": "platform_commission",
                    "status": "accrued",
                    "period": now.format("%Y-%m").to_string(),
                    "grossVnd": 100_000_000,
                    "commissionPercent": 5,
                    "amountVnd": 5_000_000,
                    "partnerAmountVnd": 0,
                }),
                created_at: now,
                updated_at: now,
            })
            .await
            .expect("seed commission");

        // Vendor owner requests a 10,000,000 refund (> 5,000,000 assumed
        // four-eyes threshold): self-approval is blocked, admin can.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/bookings/{booking_id}/refunds"),
            Some(&owner),
            Some(json!({ "reason": "Hoàn cọc theo thỏa thuận" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "refund: {body}");
        assert_eq!(body["data"]["amountVnd"], 10_000_000);
        assert_eq!(body["data"]["refundPercent"], 100.0);
        let refund_id = body["data"]["id"].as_str().expect("refund id").to_owned();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/refunds/{refund_id}/approve"),
            Some(&owner),
            Some(json!({ "decision": "approve", "mode": "refund" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "four-eyes: {body}");
        assert_eq!(body["error"]["code"], "FOUR_EYES_REQUIRED");
        let (status, body) = call(&app, "GET", "/api/v1/admin/refunds", Some(&admin), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["items"].as_array().expect("refunds").len(), 1);
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/refunds/{refund_id}/approve"),
            Some(&admin),
            Some(json!({ "decision": "approve", "mode": "refund" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "admin approve: {body}");
        assert_eq!(body["data"]["status"], "approved");
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/refunds/{refund_id}/pay"),
            Some(&owner),
            Some(json!({ "bankRef": "FT-EYES-1" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "pay: {body}");

        // Commission clawed back in the statement.
        let period = now.format("%Y-%m").to_string();
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/organizations/{org_id}/commission-statement?period={period}"),
            Some(&owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "statement: {body}");
        assert_eq!(body["data"]["commissionVnd"], 5_000_000);
        assert_eq!(body["data"]["clawbackVnd"], 5_000_000);
        assert_eq!(body["data"]["netVnd"], 0);
        let (status, body) = call(
            &app,
            "GET",
            &format!("/api/v1/organizations/{org_id}/commissions"),
            Some(&owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let types: Vec<&str> = body["data"]["items"]
            .as_array()
            .expect("commissions")
            .iter()
            .filter_map(|item| item["type"].as_str())
            .collect();
        assert!(types.contains(&"clawback"), "{types:?}");
    }
}
