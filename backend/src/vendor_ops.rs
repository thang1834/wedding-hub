//! Vendor operations (GĐ4, features #73-#94): CRM pipeline integrated
//! with GĐ2 RFQ leads, operations calendar, staff/freelancer profiles
//! synced to GĐ3 bookable resources, crew assignment, shifts/leave/
//! attendance, per-job compensation + payroll periods, garment and
//! equipment inventory with fitting/handover/cleaning/maintenance,
//! studio shoot/gallery proofing/retouch/album/delivery, venue halls/
//! banquet/BEO, makeup subjects/trials, wedding cars, tráp sets,
//! internal tasks/handover, vendor reports, versioned templates,
//! branch transfers and spreadsheet-style imports.
//!
//! Money numbers (extra-photo price, overtime rates, compensation
//! rules, asset deposits) are vendor configuration entered by the
//! vendor; nothing here invents a market standard. Storage follows the
//! JSONB aggregate pattern (migration 0006), `scope_id` is the vendor
//! organization; booking-scoped kinds carry payload.bookingId and are
//! only exposed to the booking's couple or vendor members.

use crate::audit;
use crate::auth::{hash_token, AuthUser};
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::MarketplaceEntity;
use crate::notifications;
use crate::rbac::{
    Principal, ROLE_PLATFORM_ADMIN, ROLE_VENDOR_MANAGER, ROLE_VENDOR_OWNER, ROLE_VENDOR_STAFF,
};
use crate::routes::RequestId;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fmt::Write as _;
use uuid::Uuid;

const CRM_LEADS: &str = "crm_leads";
const STAFF: &str = "staff_profiles";
const CREW: &str = "crew_assignments";
const SHIFTS: &str = "staff_shifts";
const LEAVE: &str = "leave_requests";
const ATTENDANCE: &str = "attendances";
const COMP_RULES: &str = "compensation_rules";
const PAYROLL: &str = "payroll_periods";
const PAYSLIPS: &str = "payslips";
const GARMENTS: &str = "garment_units";
const FITTINGS: &str = "fitting_appointments";
const HANDOVERS: &str = "garment_handovers";
const EQUIPMENT: &str = "equipment_units";
const EQUIP_RENTALS: &str = "equipment_rentals";
const PHOTO_SESSIONS: &str = "photo_sessions";
const GALLERIES: &str = "photo_galleries";
const RETOUCH: &str = "retouch_jobs";
const ALBUMS: &str = "album_designs";
const DELIVERIES: &str = "deliveries";
const HALLS: &str = "halls";
const BANQUETS: &str = "banquet_details";
const TASTINGS: &str = "food_tastings";
const BEOS: &str = "beo_documents";
const MAKEUP_SUBJECTS: &str = "makeup_subjects";
const MAKEUP_TRIALS: &str = "makeup_trials";
const VEHICLES: &str = "vehicles";
const TRANSPORT: &str = "transport_details";
const TRAY_SETS: &str = "tray_sets";
const TRAY_DELIVERIES: &str = "tray_deliveries";
const TASKS: &str = "internal_tasks";
const TEMPLATES: &str = "vendor_templates";
const TRANSFERS: &str = "resource_transfers";
const IMPORTS: &str = "vendor_imports";
// Existing kinds read/written for integration.
const BOOKINGS: &str = "bookings";
const RESOURCES: &str = "bookable_resources";
const RESERVATIONS: &str = "resource_reservations";
const VENDOR_LEADS: &str = "vendor_leads";
const QUOTE_REQUESTS: &str = "quote_requests";
const VENDOR_QUOTES: &str = "vendor_quotes";
const RECEIVABLES: &str = "receivables";
const BLACKOUTS: &str = "blackout_periods";

const MANAGERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER];
const MEMBERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER, ROLE_VENDOR_STAFF];
const OWNER: &[&str] = &[ROLE_VENDOR_OWNER];

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/organizations/{id}/crm-leads",
            get(list_crm).post(create_crm),
        )
        .route(
            "/api/v1/organizations/{id}/crm-leads/{lead_id}",
            patch(patch_crm),
        )
        .route(
            "/api/v1/organizations/{id}/crm-leads/{lead_id}/convert-to-quote",
            post(convert_crm),
        )
        .route(
            "/api/v1/organizations/{id}/operations-calendar",
            get(ops_calendar),
        )
        .route(
            "/api/v1/organizations/{id}/staff-profiles",
            get(list_staff).post(create_staff),
        )
        .route(
            "/api/v1/organizations/{id}/staff-profiles/{staff_id}",
            patch(patch_staff),
        )
        .route(
            "/api/v1/bookings/{id}/crew-assignments",
            get(list_crew).post(create_crew),
        )
        .route("/api/v1/crew-assignments/{id}/respond", post(respond_crew))
        .route("/api/v1/crew-assignments/{id}/replace", post(replace_crew))
        .route("/api/v1/crew-assignments/{id}/status", post(crew_status))
        .route("/api/v1/me/assignments", get(my_assignments))
        .route(
            "/api/v1/organizations/{id}/shifts",
            get(list_shifts).post(create_shift),
        )
        .route(
            "/api/v1/organizations/{id}/leave-requests",
            get(list_leave).post(create_leave),
        )
        .route(
            "/api/v1/organizations/{id}/leave-requests/{leave_id}/decide",
            post(decide_leave),
        )
        .route("/api/v1/attendances/check-in", post(check_in))
        .route("/api/v1/attendances/check-out", post(check_out))
        .route(
            "/api/v1/organizations/{id}/attendances",
            get(list_attendance),
        )
        .route(
            "/api/v1/organizations/{id}/compensation-rules",
            get(list_comp_rules).post(create_comp_rule),
        )
        .route(
            "/api/v1/organizations/{id}/payroll-periods",
            get(list_payroll).post(create_payroll),
        )
        .route(
            "/api/v1/organizations/{id}/payroll-periods/{period_id}/lock",
            post(lock_payroll),
        )
        .route(
            "/api/v1/organizations/{id}/payroll-periods/{period_id}/export",
            get(export_payroll),
        )
        .route("/api/v1/me/payslips", get(my_payslips))
        .route(
            "/api/v1/organizations/{id}/garment-units",
            get(list_garments).post(create_garment),
        )
        .route(
            "/api/v1/organizations/{id}/garment-units/{unit_id}",
            patch(patch_garment),
        )
        .route(
            "/api/v1/bookings/{id}/fitting-appointments",
            get(list_fittings).post(create_fitting),
        )
        .route(
            "/api/v1/bookings/{id}/garment-handovers",
            get(list_handovers).post(create_handover),
        )
        .route(
            "/api/v1/garment-handovers/{id}/inspect",
            post(inspect_handover),
        )
        .route(
            "/api/v1/organizations/{id}/equipment-units",
            get(list_equipment).post(create_equipment),
        )
        .route(
            "/api/v1/organizations/{id}/equipment-units/{unit_id}",
            patch(patch_equipment),
        )
        .route(
            "/api/v1/organizations/{id}/equipment-rentals",
            get(list_equip_rentals).post(create_equip_rental),
        )
        .route(
            "/api/v1/equipment-rentals/{id}/return",
            post(return_equip_rental),
        )
        .route(
            "/api/v1/bookings/{id}/photo-session",
            get(get_photo_session).put(put_photo_session),
        )
        .route(
            "/api/v1/bookings/{id}/photo-gallery/publish",
            post(publish_gallery),
        )
        .route(
            "/api/v1/bookings/{id}/photo-gallery",
            get(get_booking_gallery),
        )
        .route("/api/v1/public/galleries/{token}", get(public_gallery))
        .route(
            "/api/v1/public/galleries/{token}/selection",
            put(public_selection),
        )
        .route(
            "/api/v1/bookings/{id}/retouch-jobs",
            get(list_retouch).post(create_retouch),
        )
        .route("/api/v1/retouch-jobs/{id}/review", post(review_retouch))
        .route(
            "/api/v1/bookings/{id}/album-designs",
            get(list_albums).post(create_album),
        )
        .route("/api/v1/album-designs/{id}/approve", post(approve_album))
        .route(
            "/api/v1/bookings/{id}/deliveries",
            get(list_deliveries).post(create_delivery),
        )
        .route(
            "/api/v1/organizations/{id}/halls",
            get(list_halls).post(create_hall),
        )
        .route(
            "/api/v1/organizations/{id}/halls/{hall_id}",
            patch(patch_hall),
        )
        .route(
            "/api/v1/bookings/{id}/banquet-detail",
            get(get_banquet).patch(patch_banquet),
        )
        .route(
            "/api/v1/bookings/{id}/banquet-detail/sync-seating",
            post(sync_seating),
        )
        .route(
            "/api/v1/bookings/{id}/food-tastings",
            get(list_tastings).post(create_tasting),
        )
        .route("/api/v1/bookings/{id}/beo", get(get_beo).put(put_beo))
        .route(
            "/api/v1/bookings/{id}/makeup-subjects",
            get(list_makeup_subjects).post(create_makeup_subject),
        )
        .route(
            "/api/v1/bookings/{id}/makeup-trials",
            get(list_makeup_trials).post(create_makeup_trial),
        )
        .route(
            "/api/v1/organizations/{id}/vehicles",
            get(list_vehicles).post(create_vehicle),
        )
        .route(
            "/api/v1/organizations/{id}/vehicles/{vehicle_id}",
            patch(patch_vehicle),
        )
        .route(
            "/api/v1/bookings/{id}/transport-detail",
            get(get_transport).patch(patch_transport),
        )
        .route(
            "/api/v1/bookings/{id}/tray-set",
            get(get_tray_set).put(put_tray_set),
        )
        .route(
            "/api/v1/bookings/{id}/tray-deliveries",
            get(list_tray_deliveries).post(create_tray_delivery),
        )
        .route(
            "/api/v1/organizations/{id}/internal-tasks",
            get(list_tasks).post(create_task),
        )
        .route(
            "/api/v1/organizations/{id}/internal-tasks/{task_id}",
            patch(patch_task),
        )
        .route(
            "/api/v1/organizations/{id}/internal-tasks/handover",
            post(handover_tasks),
        )
        .route("/api/v1/organizations/{id}/reports/{kind}", get(report))
        .route(
            "/api/v1/organizations/{id}/templates",
            get(list_templates).post(create_template),
        )
        .route(
            "/api/v1/organizations/{id}/templates/{template_id}/render",
            post(render_template),
        )
        .route(
            "/api/v1/organizations/{id}/resource-transfers",
            get(list_transfers).post(create_transfer),
        )
        .route(
            "/api/v1/organizations/{id}/resource-transfers/{transfer_id}/complete",
            post(complete_transfer),
        )
        .route(
            "/api/v1/organizations/{id}/imports/preview",
            post(import_preview),
        )
        .route(
            "/api/v1/organizations/{id}/imports/confirm",
            post(import_confirm),
        )
}

// ---------------------------------------------------------------------------
// Helpers (same conventions as booking.rs)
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
fn require_datetime(payload: &Value, field: &str) -> ApiResult<DateTime<Utc>> {
    parse_datetime(s(payload, field)).ok_or_else(|| {
        ApiError::validation(field, "INVALID_VALUE", "Thời gian không hợp lệ (ISO 8601).")
    })
}
fn require_interval(
    payload: &Value,
    start: &str,
    end: &str,
) -> ApiResult<(DateTime<Utc>, DateTime<Utc>)> {
    let starts = require_datetime(payload, start)?;
    let ends = require_datetime(payload, end)?;
    if ends <= starts {
        return Err(ApiError::validation(
            end,
            "INVALID_VALUE",
            "Thời gian kết thúc phải sau thời gian bắt đầu.",
        ));
    }
    Ok((starts, ends))
}
fn overlaps(
    a_start: DateTime<Utc>,
    a_end: DateTime<Utc>,
    b_start: DateTime<Utc>,
    b_end: DateTime<Utc>,
) -> bool {
    a_start < b_end && b_start < a_end
}
fn percent_of(amount_vnd: i64, percent: f64) -> i64 {
    let amount: f64 = amount_vnd.to_string().parse().unwrap_or(0.0);
    format!("{:.0}", (amount * percent / 100.0).round())
        .parse()
        .unwrap_or(0)
}
fn money_to_float(value: i64) -> f64 {
    value.to_string().parse().unwrap_or(0.0)
}
fn money_from_float(value: f64) -> i64 {
    format!("{:.0}", value.round()).parse().unwrap_or(0)
}

async fn all(state: &AppState, kind: &str) -> ApiResult<Vec<MarketplaceEntity>> {
    state.store.marketplace_entities(kind).await
}
async fn org_entities(
    state: &AppState,
    kind: &str,
    org_id: Uuid,
) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(all(state, kind)
        .await?
        .into_iter()
        .filter(|e| e.scope_id == Some(org_id))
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
    org_id: Uuid,
    id: Uuid,
) -> ApiResult<MarketplaceEntity> {
    let entity = get_entity(state, kind, id).await?;
    if entity.scope_id == Some(org_id) {
        Ok(entity)
    } else {
        Err(ApiError::not_found())
    }
}
fn entity_view(entity: &MarketplaceEntity) -> Value {
    let mut view = entity.payload.clone();
    if let Some(object) = view.as_object_mut() {
        object.insert("id".to_owned(), json!(entity.id));
        object
            .entry("organizationId".to_owned())
            .or_insert_with(|| json!(entity.scope_id));
        object.insert("createdAt".to_owned(), json!(entity.created_at));
        object.insert("updatedAt".to_owned(), json!(entity.updated_at));
        object.remove("tokenHash");
        object.remove("otpHash");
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
/// Load a booking and check the caller is its couple, a vendor member
/// or platform admin. `vendor_only` rejects the couple side.
async fn load_booking(
    state: &AppState,
    principal: &Principal,
    booking_id: Uuid,
    vendor_only: bool,
) -> ApiResult<MarketplaceEntity> {
    let booking = get_entity(state, BOOKINGS, booking_id).await?;
    let is_couple = uuid_of(&booking.payload, "coupleUserId") == Some(principal.user_id);
    let is_vendor = booking
        .scope_id
        .is_some_and(|org| principal.role_in_org(org).is_some());
    if is_vendor || is_admin(principal) || (is_couple && !vendor_only) {
        Ok(booking)
    } else {
        Err(ApiError::not_found())
    }
}
fn org_of(entity: &MarketplaceEntity) -> ApiResult<Uuid> {
    entity.scope_id.ok_or_else(ApiError::not_found)
}
async fn booking_entities(
    state: &AppState,
    kind: &str,
    booking: &MarketplaceEntity,
) -> ApiResult<Vec<MarketplaceEntity>> {
    Ok(org_entities(state, kind, org_of(booking)?)
        .await?
        .into_iter()
        .filter(|e| uuid_of(&e.payload, "bookingId") == Some(booking.id))
        .collect())
}
/// Singleton booking-scoped document (photo session, banquet, BEO...).
async fn booking_singleton(
    state: &AppState,
    kind: &str,
    booking: &MarketplaceEntity,
) -> ApiResult<Option<MarketplaceEntity>> {
    Ok(booking_entities(state, kind, booking)
        .await?
        .into_iter()
        .next())
}
async fn upsert_booking_singleton(
    state: &AppState,
    kind: &str,
    booking: &MarketplaceEntity,
    mut payload: Value,
) -> ApiResult<MarketplaceEntity> {
    set(&mut payload, "bookingId", json!(booking.id));
    match booking_singleton(state, kind, booking).await? {
        Some(existing) => {
            let mut entity = existing;
            entity.payload = payload;
            save_entity(state, &entity).await
        }
        None => create_entity(state, kind, booking.scope_id, payload).await,
    }
}
fn query_str<'a>(query: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    query.get(key).map(String::as_str).filter(|v| !v.is_empty())
}

// ---------------------------------------------------------------------------
// CRM pipeline (#73), integrated with GĐ2 vendor_leads
// ---------------------------------------------------------------------------

const CRM_STATUSES: &[&str] = &["new", "contacted", "consulting", "quoted", "won", "lost"];

async fn crm_view(state: &AppState, lead: &MarketplaceEntity) -> Value {
    if lead.kind == VENDOR_LEADS {
        let request = match uuid_of(&lead.payload, "requestId") {
            Some(id) => state
                .store
                .marketplace_entity(QUOTE_REQUESTS, id)
                .await
                .ok()
                .flatten(),
            None => None,
        };
        let req = request.as_ref().map(|r| &r.payload);
        return json!({
            "id": lead.id, "organizationId": lead.scope_id, "source": "platform_rfq",
            "requestId": lead.payload.get("requestId").cloned().unwrap_or(Value::Null),
            "customerName": req.and_then(|p| s(p, "coupleName")).unwrap_or_default(),
            "phone": req.and_then(|p| s(p, "phone")).unwrap_or_default(),
            "weddingDate": req.and_then(|p| p.get("eventDate").cloned()).unwrap_or(Value::Null),
            "budgetMinVnd": req.map_or(0, |p| i(p, "budgetMinVnd")),
            "budgetMaxVnd": req.map_or(0, |p| i(p, "budgetMaxVnd")),
            "category": req.and_then(|p| s(p, "category")).unwrap_or_default(),
            "needs": req.and_then(|p| s(p, "needs")).unwrap_or_default(),
            "status": s(&lead.payload, "crmStatus").unwrap_or("new"),
            "assigneeStaffId": lead.payload.get("assigneeStaffId").cloned().unwrap_or(Value::Null),
            "lostReason": lead.payload.get("lostReason").cloned().unwrap_or(Value::Null),
            "sourceLocked": true, "createdAt": lead.created_at, "updatedAt": lead.updated_at,
        });
    }
    entity_view(lead)
}

async fn list_crm(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut views = Vec::new();
    for lead in org_entities(&state, VENDOR_LEADS, org_id).await? {
        views.push(crm_view(&state, &lead).await);
    }
    for lead in org_entities(&state, CRM_LEADS, org_id).await? {
        views.push(entity_view(&lead));
    }
    if let Some(status) = query_str(&query, "status") {
        views.retain(|v| s(v, "status") == Some(status));
    }
    if let Some(source) = query_str(&query, "source") {
        views.retain(|v| s(v, "source") == Some(source));
    }
    if let Some(assignee) = query_str(&query, "assigneeStaffId") {
        views.retain(|v| s(v, "assigneeStaffId") == Some(assignee));
    }
    if let Some(branch) = query_str(&query, "branchId") {
        views.retain(|v| s(v, "branchId") == Some(branch));
    }
    Ok(ok(&request_id.0, json!({ "items": views })))
}

async fn create_crm(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_fields(&body, &["customerName"])?;
    require_enum(&body, "status", CRM_STATUSES, "new")?;
    // Source-dispute guard: same phone + wedding date already in an
    // active pipeline is a conflict, not a second lead to fight over.
    let phone = s(&body, "phone").unwrap_or_default().trim().to_owned();
    if !phone.is_empty() {
        let duplicate = org_entities(&state, CRM_LEADS, org_id)
            .await?
            .into_iter()
            .any(|lead| {
                s(&lead.payload, "phone").unwrap_or_default().trim() == phone
                    && s(&lead.payload, "weddingDate") == s(&body, "weddingDate")
                    && !matches!(s(&lead.payload, "status"), Some("lost" | "won"))
            });
        if duplicate {
            return Err(ApiError::conflict("LEAD_DUPLICATE", "Khách này đã có trong pipeline với cùng ngày cưới; nguồn khách giữ nguyên cho người phụ trách hiện tại."));
        }
    }
    let mut payload = json!({ "organizationId": org_id, "source": "manual", "status": "new", "sourceLocked": true });
    merge_patch(
        &mut payload,
        &body,
        &[
            "customerName",
            "phone",
            "email",
            "weddingDate",
            "budgetMinVnd",
            "budgetMaxVnd",
            "category",
            "needs",
            "source",
            "status",
            "assigneeStaffId",
            "branchId",
            "notes",
            "nextFollowUpAt",
        ],
    );
    let lead = create_entity(&state, CRM_LEADS, Some(org_id), payload).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "crm_lead.created",
        CRM_LEADS,
        lead.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&lead)))
}

async fn patch_crm(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, lead_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(&body, "status", CRM_STATUSES, "new")?;
    if s(&body, "status") == Some("lost")
        && s(&body, "lostReason").unwrap_or_default().trim().is_empty()
    {
        return Err(ApiError::validation(
            "lostReason",
            "REQUIRED",
            "Lead mất cần ghi lý do mất.",
        ));
    }
    // Platform RFQ leads keep CRM fields on the vendor_lead row so the
    // GĐ2 inbox and CRM pipeline never diverge.
    if let Ok(mut lead) = get_scoped(&state, VENDOR_LEADS, org_id, lead_id).await {
        if let Some(status) = s(&body, "status") {
            set(&mut lead.payload, "crmStatus", json!(status));
        }
        merge_patch(
            &mut lead.payload,
            &body,
            &[
                "assigneeStaffId",
                "lostReason",
                "notes",
                "nextFollowUpAt",
                "branchId",
            ],
        );
        let lead = save_entity(&state, &lead).await?;
        return Ok(ok(&request_id.0, crm_view(&state, &lead).await));
    }
    let mut lead = get_scoped(&state, CRM_LEADS, org_id, lead_id).await?;
    merge_patch(
        &mut lead.payload,
        &body,
        &[
            "customerName",
            "phone",
            "email",
            "weddingDate",
            "budgetMinVnd",
            "budgetMaxVnd",
            "category",
            "needs",
            "status",
            "assigneeStaffId",
            "lostReason",
            "notes",
            "nextFollowUpAt",
            "branchId",
        ],
    );
    let lead = save_entity(&state, &lead).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "crm_lead.updated",
        CRM_LEADS,
        lead.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&lead)))
}

async fn convert_crm(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, lead_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let platform_lead = get_scoped(&state, VENDOR_LEADS, org_id, lead_id).await.ok();
    let manual_lead = if platform_lead.is_none() {
        Some(get_scoped(&state, CRM_LEADS, org_id, lead_id).await?)
    } else {
        None
    };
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
        line_items.push(json!({ "label": label, "quantity": item.get("quantity").cloned().unwrap_or(json!(1)), "unitPriceVnd": unit_price, "amountVnd": amount }));
    }
    let request_id_value = platform_lead
        .as_ref()
        .and_then(|l| uuid_of(&l.payload, "requestId"));
    let quote = create_entity(&state, VENDOR_QUOTES, Some(org_id), json!({
        "leadId": lead_id, "requestId": request_id_value, "organizationId": org_id,
        "vendorName": "", "version": 1,
        "status": if platform_lead.is_some() { "active" } else { "draft_crm" },
        "validUntil": s(&body, "validUntil").unwrap_or_default(),
        "lineItems": line_items, "subtotalVnd": subtotal,
        "vatIncluded": b(&body, "vatIncluded"), "vatRatePercent": body.get("vatRatePercent").cloned().unwrap_or(json!(0)),
        "vatAmountVnd": 0, "totalVnd": subtotal,
        "terms": s(&body, "terms").unwrap_or_default(), "excludes": [],
    })).await?;
    if let Some(mut lead) = platform_lead {
        set(&mut lead.payload, "crmStatus", json!("quoted"));
        set(&mut lead.payload, "status", json!("responded"));
        save_entity(&state, &lead).await?;
    }
    if let Some(mut lead) = manual_lead {
        set(&mut lead.payload, "status", json!("quoted"));
        set(&mut lead.payload, "quoteId", json!(quote.id));
        save_entity(&state, &lead).await?;
    }
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "crm_lead.converted_to_quote",
        VENDOR_QUOTES,
        quote.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&quote)))
}

// ---------------------------------------------------------------------------
// Operations calendar (#74)
// ---------------------------------------------------------------------------

async fn ops_calendar(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let from = parse_datetime(query_str(&query, "from"));
    let to = parse_datetime(query_str(&query, "to"));
    let branch = query_str(&query, "branchId").map(str::to_owned);
    let mut items: Vec<Value> = Vec::new();
    let mut push = |kind: &str,
                    title: String,
                    starts: Option<DateTime<Utc>>,
                    ends: Option<DateTime<Utc>>,
                    booking_id: Option<Uuid>,
                    staff_id: Option<Uuid>,
                    branch_id: Option<&str>| {
        let Some(starts) = starts else { return };
        if from.is_some_and(|f| starts < f) || to.is_some_and(|t| starts > t) {
            return;
        }
        if let (Some(want), Some(have)) = (&branch, branch_id) {
            if want != have {
                return;
            }
        }
        items.push(json!({ "kind": kind, "title": title, "startsAt": starts, "endsAt": ends, "bookingId": booking_id, "staffId": staff_id, "branchId": branch_id }));
    };
    for booking in org_entities(&state, BOOKINGS, org_id).await? {
        if matches!(s(&booking.payload, "status"), Some("cancelled" | "no_show")) {
            continue;
        }
        push(
            "booking",
            format!(
                "Thực hiện booking {}",
                s(&booking.payload, "vendorName").unwrap_or_default()
            ),
            parse_datetime(s(&booking.payload, "startsAt")),
            parse_datetime(s(&booking.payload, "endsAt")),
            Some(booking.id),
            None,
            s(&booking.payload, "branchId"),
        );
    }
    for (kind, label, start_key, end_key) in [
        (FITTINGS, "Fitting váy", "startsAt", "endsAt"),
        (TASTINGS, "Thử món", "startsAt", "endsAt"),
        (MAKEUP_TRIALS, "Thử makeup", "startsAt", "endsAt"),
        (SHIFTS, "Ca làm", "startsAt", "endsAt"),
    ] {
        for entity in org_entities(&state, kind, org_id).await? {
            push(
                kind,
                label.to_owned(),
                parse_datetime(s(&entity.payload, start_key)),
                parse_datetime(s(&entity.payload, end_key)),
                uuid_of(&entity.payload, "bookingId"),
                uuid_of(&entity.payload, "staffId"),
                s(&entity.payload, "branchId"),
            );
        }
    }
    for session in org_entities(&state, PHOTO_SESSIONS, org_id).await? {
        push(
            "photo_session",
            "Buổi chụp".to_owned(),
            parse_datetime(s(&session.payload, "startsAt")),
            parse_datetime(s(&session.payload, "endsAt")),
            uuid_of(&session.payload, "bookingId"),
            None,
            s(&session.payload, "branchId"),
        );
    }
    for task in org_entities(&state, TASKS, org_id).await? {
        if s(&task.payload, "status") == Some("done") {
            continue;
        }
        push(
            "internal_task",
            s(&task.payload, "title")
                .unwrap_or("Việc nội bộ")
                .to_owned(),
            parse_datetime(s(&task.payload, "dueAt")),
            None,
            uuid_of(&task.payload, "bookingId"),
            uuid_of(&task.payload, "assigneeStaffId"),
            s(&task.payload, "branchId"),
        );
    }
    items.sort_by(|a, b| s(a, "startsAt").cmp(&s(b, "startsAt")));
    Ok(ok(&request_id.0, json!({ "items": items })))
}

// ---------------------------------------------------------------------------
// Staff profiles (#75) synced to GĐ3 resources
// ---------------------------------------------------------------------------

const STAFF_FIELDS: &[&str] = &[
    "displayName",
    "userId",
    "employmentType",
    "roles",
    "skills",
    "serviceAreas",
    "branchId",
    "maxShiftsPerDay",
    "minRestHours",
    "phone",
    "email",
    "status",
    "notes",
];

async fn list_staff(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut staff = org_entities(&state, STAFF, org_id).await?;
    if let Some(branch) = query_str(&query, "branchId") {
        staff.retain(|e| s(&e.payload, "branchId") == Some(branch));
    }
    if let Some(role) = query_str(&query, "role") {
        staff.retain(|e| {
            arr(&e.payload, "roles")
                .iter()
                .any(|r| r.as_str() == Some(role))
        });
    }
    Ok(ok(&request_id.0, items_view(&staff)))
}

async fn create_staff(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    crate::growth::ensure_plan_capacity(&state, org_id, "staff").await?;
    require_fields(&body, &["displayName"])?;
    require_enum(
        &body,
        "employmentType",
        &["employee", "freelancer", "collaborator"],
        "employee",
    )?;
    let mut payload = json!({ "organizationId": org_id, "employmentType": "employee", "roles": [], "skills": [], "serviceAreas": [], "maxShiftsPerDay": 2, "minRestHours": 8, "status": "active" });
    merge_patch(&mut payload, &body, STAFF_FIELDS);
    // Availability sync: every staff profile gets a GĐ3 bookable
    // resource so holds/availability see the same person.
    let resource = create_entity(
        &state,
        RESOURCES,
        Some(org_id),
        json!({
            "organizationId": org_id, "name": s(&payload, "displayName").unwrap_or_default(),
            "kind": "staff", "capacity": 1, "bufferBeforeMinutes": 0, "bufferAfterMinutes": 0,
            "workingHours": body.get("workingHours").cloned().unwrap_or(json!({})),
            "active": true, "branchId": payload.get("branchId").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    set(&mut payload, "resourceId", json!(resource.id));
    let staff = create_entity(&state, STAFF, Some(org_id), payload).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "staff.created",
        STAFF,
        staff.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&staff)))
}

async fn patch_staff(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, staff_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_enum(
        &body,
        "status",
        &["active", "on_leave", "inactive"],
        "active",
    )?;
    let mut staff = get_scoped(&state, STAFF, org_id, staff_id).await?;
    merge_patch(&mut staff.payload, &body, STAFF_FIELDS);
    let staff = save_entity(&state, &staff).await?;
    if let Some(resource_id) = uuid_of(&staff.payload, "resourceId") {
        if let Ok(mut resource) = get_scoped(&state, RESOURCES, org_id, resource_id).await {
            set(
                &mut resource.payload,
                "active",
                json!(s(&staff.payload, "status") == Some("active")),
            );
            set(
                &mut resource.payload,
                "name",
                json!(s(&staff.payload, "displayName").unwrap_or_default()),
            );
            if let Some(hours) = body.get("workingHours") {
                set(&mut resource.payload, "workingHours", hours.clone());
            }
            save_entity(&state, &resource).await?;
        }
    }
    Ok(ok(&request_id.0, entity_view(&staff)))
}

// ---------------------------------------------------------------------------
// Crew assignment (#76)
// ---------------------------------------------------------------------------

async fn check_crew_conflict(
    state: &AppState,
    org_id: Uuid,
    staff: &MarketplaceEntity,
    starts: DateTime<Utc>,
    ends: DateTime<Utc>,
    exclude: Option<Uuid>,
) -> ApiResult<()> {
    if s(&staff.payload, "status") != Some("active") {
        return Err(ApiError::conflict(
            "STAFF_INACTIVE",
            "Nhân sự không ở trạng thái sẵn sàng nhận việc.",
        ));
    }
    for assignment in org_entities(state, CREW, org_id).await? {
        if Some(assignment.id) == exclude {
            continue;
        }
        if uuid_of(&assignment.payload, "staffId") != Some(staff.id) {
            continue;
        }
        if !matches!(
            s(&assignment.payload, "status"),
            Some("invited" | "confirmed")
        ) {
            continue;
        }
        if let (Some(a_start), Some(a_end)) = (
            parse_datetime(s(&assignment.payload, "startsAt")),
            parse_datetime(s(&assignment.payload, "endsAt")),
        ) {
            if overlaps(starts, ends, a_start, a_end) {
                return Err(ApiError::conflict(
                    "CREW_OVERLAP",
                    "Nhân sự đã có phân công trùng giờ.",
                ));
            }
        }
    }
    for leave in org_entities(state, LEAVE, org_id).await? {
        if uuid_of(&leave.payload, "staffId") == Some(staff.id)
            && s(&leave.payload, "status") == Some("approved")
            && parse_datetime(s(&leave.payload, "startsAt")).is_some_and(|ls| {
                parse_datetime(s(&leave.payload, "endsAt"))
                    .is_some_and(|le| overlaps(starts, ends, ls, le))
            })
        {
            return Err(ApiError::conflict(
                "STAFF_ON_LEAVE",
                "Nhân sự đang nghỉ phép trong khoảng giờ này.",
            ));
        }
    }
    Ok(())
}

async fn list_crew(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, CREW, &booking).await?),
    ))
}

async fn create_crew(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MANAGERS)?;
    let staff_id = uuid_of(&body, "staffId")
        .ok_or_else(|| ApiError::validation("staffId", "REQUIRED", "Chưa chọn nhân sự."))?;
    let staff = get_scoped(&state, STAFF, org_id, staff_id).await?;
    let starts = parse_datetime(s(&body, "startsAt"))
        .or_else(|| parse_datetime(s(&booking.payload, "startsAt")))
        .ok_or_else(|| {
            ApiError::validation("startsAt", "REQUIRED", "Thiếu giờ bắt đầu phân công.")
        })?;
    let ends = parse_datetime(s(&body, "endsAt"))
        .or_else(|| parse_datetime(s(&booking.payload, "endsAt")))
        .ok_or_else(|| {
            ApiError::validation("endsAt", "REQUIRED", "Thiếu giờ kết thúc phân công.")
        })?;
    if ends <= starts {
        return Err(ApiError::validation(
            "endsAt",
            "INVALID_VALUE",
            "Giờ kết thúc phải sau giờ bắt đầu.",
        ));
    }
    check_crew_conflict(&state, org_id, &staff, starts, ends, None).await?;
    let assignment = create_entity(&state, CREW, Some(org_id), json!({
        "organizationId": org_id, "bookingId": booking_id, "staffId": staff_id,
        "staffName": s(&staff.payload, "displayName").unwrap_or_default(),
        "userId": staff.payload.get("userId").cloned().unwrap_or(Value::Null),
        "role": s(&body, "role").unwrap_or_default(), "startsAt": starts, "endsAt": ends,
        "status": "invited", "branchId": staff.payload.get("branchId").cloned().unwrap_or(Value::Null),
        "notes": s(&body, "notes").unwrap_or_default(),
    })).await?;
    if let Some(user_id) = uuid_of(&staff.payload, "userId") {
        let _ = notifications::notify(
            &state,
            user_id,
            Some(org_id),
            "crew_invited",
            &[("detail", "Bạn có phân công ekip mới cần xác nhận.")],
        )
        .await;
    }
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "crew.invited",
        CREW,
        assignment.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&assignment)))
}

async fn respond_crew(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(assignment_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut assignment = get_entity(&state, CREW, assignment_id).await?;
    let org_id = org_of(&assignment)?;
    let is_self = uuid_of(&assignment.payload, "userId") == Some(principal.user_id);
    if !is_self {
        require_org_roles(&principal, org_id, MANAGERS)?;
    }
    require_enum(&body, "response", &["confirmed", "declined"], "confirmed")?;
    if s(&assignment.payload, "status") != Some("invited") {
        return Err(ApiError::conflict(
            "CREW_STATE",
            "Phân công không còn ở trạng thái chờ xác nhận.",
        ));
    }
    set(
        &mut assignment.payload,
        "status",
        json!(s(&body, "response").unwrap_or("confirmed")),
    );
    set(&mut assignment.payload, "respondedAt", json!(Utc::now()));
    let assignment = save_entity(&state, &assignment).await?;
    Ok(ok(&request_id.0, entity_view(&assignment)))
}

async fn replace_crew(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(assignment_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut old = get_entity(&state, CREW, assignment_id).await?;
    let org_id = org_of(&old)?;
    require_org_roles(&principal, org_id, MANAGERS)?;
    let new_staff_id = uuid_of(&body, "staffId").ok_or_else(|| {
        ApiError::validation("staffId", "REQUIRED", "Chưa chọn nhân sự thay thế.")
    })?;
    let staff = get_scoped(&state, STAFF, org_id, new_staff_id).await?;
    let starts = require_datetime(&old.payload, "startsAt")?;
    let ends = require_datetime(&old.payload, "endsAt")?;
    check_crew_conflict(&state, org_id, &staff, starts, ends, Some(old.id)).await?;
    set(&mut old.payload, "status", json!("replaced"));
    set(
        &mut old.payload,
        "replaceReason",
        json!(s(&body, "reason").unwrap_or_default()),
    );
    save_entity(&state, &old).await?;
    let assignment = create_entity(&state, CREW, Some(org_id), json!({
        "organizationId": org_id, "bookingId": old.payload.get("bookingId").cloned().unwrap_or(Value::Null),
        "staffId": new_staff_id, "staffName": s(&staff.payload, "displayName").unwrap_or_default(),
        "userId": staff.payload.get("userId").cloned().unwrap_or(Value::Null),
        "role": old.payload.get("role").cloned().unwrap_or(json!("")), "startsAt": starts, "endsAt": ends,
        "status": "invited", "replacesAssignmentId": old.id,
    })).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "crew.replaced",
        CREW,
        assignment.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&assignment)))
}

async fn crew_status(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(assignment_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut assignment = get_entity(&state, CREW, assignment_id).await?;
    let org_id = org_of(&assignment)?;
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_enum(
        &body,
        "status",
        &["completed", "absent", "cancelled"],
        "completed",
    )?;
    set(
        &mut assignment.payload,
        "status",
        json!(s(&body, "status").unwrap_or("completed")),
    );
    set(&mut assignment.payload, "completedAt", json!(Utc::now()));
    let assignment = save_entity(&state, &assignment).await?;
    Ok(ok(&request_id.0, entity_view(&assignment)))
}

async fn my_assignments(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mine: Vec<MarketplaceEntity> = all(&state, CREW)
        .await?
        .into_iter()
        .filter(|a| uuid_of(&a.payload, "userId") == Some(principal.user_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&mine)))
}

// ---------------------------------------------------------------------------
// Shifts, leave, attendance (#77)
// ---------------------------------------------------------------------------

async fn list_shifts(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut shifts = org_entities(&state, SHIFTS, org_id).await?;
    if let Some(staff) = query_str(&query, "staffId") {
        shifts.retain(|e| s(&e.payload, "staffId") == Some(staff));
    }
    Ok(ok(&request_id.0, items_view(&shifts)))
}

async fn create_shift(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let staff_id = uuid_of(&body, "staffId")
        .ok_or_else(|| ApiError::validation("staffId", "REQUIRED", "Chưa chọn nhân sự."))?;
    let staff = get_scoped(&state, STAFF, org_id, staff_id).await?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let max_per_day = i(&staff.payload, "maxShiftsPerDay").max(1);
    let min_rest = Duration::hours(i(&staff.payload, "minRestHours").max(0));
    let existing = org_entities(&state, SHIFTS, org_id).await?;
    let same_day = existing
        .iter()
        .filter(|shift| {
            uuid_of(&shift.payload, "staffId") == Some(staff_id)
                && parse_datetime(s(&shift.payload, "startsAt"))
                    .is_some_and(|t| t.date_naive() == starts.date_naive())
        })
        .count();
    if same_day >= usize::try_from(max_per_day).unwrap_or(usize::MAX) {
        return Err(ApiError::conflict(
            "SHIFT_LIMIT",
            "Nhân sự đã chạm giới hạn ca trong ngày (cảnh báo quá tải mùa cưới).",
        ));
    }
    for shift in &existing {
        if uuid_of(&shift.payload, "staffId") != Some(staff_id) {
            continue;
        }
        if let (Some(a_start), Some(a_end)) = (
            parse_datetime(s(&shift.payload, "startsAt")),
            parse_datetime(s(&shift.payload, "endsAt")),
        ) {
            if overlaps(starts, ends, a_start, a_end) {
                return Err(ApiError::conflict(
                    "SHIFT_OVERLAP",
                    "Ca làm trùng giờ với ca đã xếp.",
                ));
            }
            let gap = if starts >= a_end {
                starts - a_end
            } else {
                a_start - ends
            };
            if gap < min_rest {
                return Err(ApiError::conflict(
                    "REST_TOO_SHORT",
                    "Khoảng nghỉ giữa hai ca ngắn hơn mức tối thiểu đã cấu hình cho nhân sự.",
                ));
            }
        }
    }
    let shift = create_entity(&state, SHIFTS, Some(org_id), json!({
        "organizationId": org_id, "staffId": staff_id,
        "staffName": s(&staff.payload, "displayName").unwrap_or_default(),
        "startsAt": starts, "endsAt": ends, "kind": s(&body, "kind").unwrap_or("regular"),
        "branchId": body.get("branchId").cloned().unwrap_or_else(|| staff.payload.get("branchId").cloned().unwrap_or(Value::Null)),
        "bookingId": body.get("bookingId").cloned().unwrap_or(Value::Null),
        "notes": s(&body, "notes").unwrap_or_default(),
    })).await?;
    Ok(created(&request_id.0, entity_view(&shift)))
}

async fn list_leave(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, LEAVE, org_id).await?),
    ))
}

async fn create_leave(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let staff_id = uuid_of(&body, "staffId")
        .ok_or_else(|| ApiError::validation("staffId", "REQUIRED", "Chưa chọn nhân sự."))?;
    get_scoped(&state, STAFF, org_id, staff_id).await?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let leave = create_entity(
        &state,
        LEAVE,
        Some(org_id),
        json!({
            "organizationId": org_id, "staffId": staff_id, "startsAt": starts, "endsAt": ends,
            "reason": s(&body, "reason").unwrap_or_default(), "status": "pending",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&leave)))
}

async fn decide_leave(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, leave_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_enum(&body, "status", &["approved", "rejected"], "approved")?;
    let mut leave = get_scoped(&state, LEAVE, org_id, leave_id).await?;
    set(
        &mut leave.payload,
        "status",
        json!(s(&body, "status").unwrap_or("approved")),
    );
    set(&mut leave.payload, "decidedBy", json!(principal.user_id));
    let leave = save_entity(&state, &leave).await?;
    // Approved leave also blocks the GĐ3 resource calendar.
    if s(&leave.payload, "status") == Some("approved") {
        if let Some(staff_id) = uuid_of(&leave.payload, "staffId") {
            if let Ok(staff) = get_scoped(&state, STAFF, org_id, staff_id).await {
                if let Some(resource_id) = uuid_of(&staff.payload, "resourceId") {
                    create_entity(&state, BLACKOUTS, Some(org_id), json!({
                        "organizationId": org_id, "resourceId": resource_id,
                        "startsAt": leave.payload.get("startsAt").cloned().unwrap_or(Value::Null),
                        "endsAt": leave.payload.get("endsAt").cloned().unwrap_or(Value::Null),
                        "reason": "Nghỉ phép đã duyệt",
                    })).await?;
                }
            }
        }
    }
    Ok(ok(&request_id.0, entity_view(&leave)))
}

async fn list_attendance(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, ATTENDANCE, org_id).await?),
    ))
}

async fn check_in(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let org_id = uuid_of(&body, "organizationId")
        .ok_or_else(|| ApiError::validation("organizationId", "REQUIRED", "Thiếu tổ chức."))?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let staff_id = uuid_of(&body, "staffId")
        .ok_or_else(|| ApiError::validation("staffId", "REQUIRED", "Chưa chọn nhân sự."))?;
    get_scoped(&state, STAFF, org_id, staff_id).await?;
    let at = parse_datetime(s(&body, "at")).unwrap_or_else(Utc::now);
    let record = create_entity(
        &state,
        ATTENDANCE,
        Some(org_id),
        json!({
            "organizationId": org_id, "staffId": staff_id,
            "shiftId": body.get("shiftId").cloned().unwrap_or(Value::Null),
            "bookingId": body.get("bookingId").cloned().unwrap_or(Value::Null),
            "checkInAt": at, "checkOutAt": null, "overtimeMinutes": 0,
            "locationNote": s(&body, "locationNote").unwrap_or_default(),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&record)))
}

async fn check_out(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let attendance_id = uuid_of(&body, "attendanceId").ok_or_else(|| {
        ApiError::validation("attendanceId", "REQUIRED", "Thiếu bản ghi chấm công.")
    })?;
    let mut record = get_entity(&state, ATTENDANCE, attendance_id).await?;
    let org_id = org_of(&record)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let at = parse_datetime(s(&body, "at")).unwrap_or_else(Utc::now);
    let check_in_at = require_datetime(&record.payload, "checkInAt")?;
    if at <= check_in_at {
        return Err(ApiError::validation(
            "at",
            "INVALID_VALUE",
            "Giờ ra phải sau giờ vào.",
        ));
    }
    let worked_minutes = (at - check_in_at).num_minutes();
    // OT is time beyond the linked shift's planned end (config, not a
    // statutory claim); without a shift, OT stays 0.
    let mut overtime = 0_i64;
    if let Some(shift_id) = uuid_of(&record.payload, "shiftId") {
        if let Ok(shift) = get_scoped(&state, SHIFTS, org_id, shift_id).await {
            if let Some(planned_end) = parse_datetime(s(&shift.payload, "endsAt")) {
                overtime = (at - planned_end).num_minutes().max(0);
            }
        }
    }
    set(&mut record.payload, "checkOutAt", json!(at));
    set(&mut record.payload, "workedMinutes", json!(worked_minutes));
    set(&mut record.payload, "overtimeMinutes", json!(overtime));
    let record = save_entity(&state, &record).await?;
    Ok(ok(&request_id.0, entity_view(&record)))
}

// ---------------------------------------------------------------------------
// Compensation rules + payroll (#78). Rates are vendor configuration.
// ---------------------------------------------------------------------------

async fn list_comp_rules(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, COMP_RULES, org_id).await?),
    ))
}

async fn create_comp_rule(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    require_enum(
        &body,
        "kind",
        &[
            "per_job_fixed",
            "percent_of_booking",
            "per_shift_fixed",
            "sales_percent",
        ],
        "per_job_fixed",
    )?;
    let mut payload = json!({ "organizationId": org_id, "active": true });
    merge_patch(
        &mut payload,
        &body,
        &[
            "kind",
            "role",
            "staffId",
            "fixedAmountVnd",
            "percent",
            "effectiveFrom",
            "effectiveTo",
            "active",
            "notes",
        ],
    );
    let rule = create_entity(&state, COMP_RULES, Some(org_id), payload).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "compensation_rule.created",
        COMP_RULES,
        rule.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&rule)))
}

async fn list_payroll(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut periods = org_entities(&state, PAYROLL, org_id).await?;
    let slips = org_entities(&state, PAYSLIPS, org_id).await?;
    let views: Vec<Value> = periods
        .drain(..)
        .map(|period| {
            let mut view = entity_view(&period);
            let mine: Vec<Value> = slips
                .iter()
                .filter(|slip| uuid_of(&slip.payload, "periodId") == Some(period.id))
                .map(entity_view)
                .collect();
            set(&mut view, "payslips", json!(mine));
            view
        })
        .collect();
    Ok(ok(&request_id.0, json!({ "items": views })))
}

async fn create_payroll(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["label"])?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let period = create_entity(
        &state,
        PAYROLL,
        Some(org_id),
        json!({
            "organizationId": org_id, "label": s(&body, "label").unwrap_or_default(),
            "startsAt": starts, "endsAt": ends, "status": "open",
            "branchId": body.get("branchId").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&period)))
}

/// Pure payroll computation: completed crew jobs + attended shifts in
/// the period, priced by the vendor's own compensation rules. A job on
/// a cancelled booking reverses (negative line) instead of paying out.
fn compute_payslip_lines(
    staff_id: Uuid,
    assignments: &[MarketplaceEntity],
    bookings: &[MarketplaceEntity],
    attendances: &[MarketplaceEntity],
    rules: &[MarketplaceEntity],
    starts: DateTime<Utc>,
    ends: DateTime<Utc>,
) -> (Vec<Value>, i64) {
    let mut lines = Vec::new();
    let mut total: i64 = 0;
    for assignment in assignments {
        if uuid_of(&assignment.payload, "staffId") != Some(staff_id) {
            continue;
        }
        if s(&assignment.payload, "status") != Some("completed") {
            continue;
        }
        let Some(at) = parse_datetime(s(&assignment.payload, "startsAt")) else {
            continue;
        };
        if at < starts || at > ends {
            continue;
        }
        let booking = bookings
            .iter()
            .find(|bk| Some(bk.id) == uuid_of(&assignment.payload, "bookingId"));
        let booking_total = booking.map_or(0, |bk| i(&bk.payload, "totalVnd"));
        let cancelled = booking.is_some_and(|bk| s(&bk.payload, "status") == Some("cancelled"));
        for rule in rules {
            if !b(&rule.payload, "active") {
                continue;
            }
            let staff_match = uuid_of(&rule.payload, "staffId").is_none_or(|id| id == staff_id);
            let role_match = s(&rule.payload, "role")
                .is_none_or(|role| role.is_empty() || Some(role) == s(&assignment.payload, "role"));
            if !staff_match || !role_match {
                continue;
            }
            let amount = match s(&rule.payload, "kind") {
                Some("per_job_fixed") => i(&rule.payload, "fixedAmountVnd"),
                Some("percent_of_booking") => {
                    percent_of(booking_total, f(&rule.payload, "percent"))
                }
                _ => continue,
            };
            let signed = if cancelled { -amount } else { amount };
            total += signed;
            lines.push(json!({
                "kind": s(&rule.payload, "kind").unwrap_or_default(),
                "assignmentId": assignment.id,
                "bookingId": assignment.payload.get("bookingId").cloned().unwrap_or(Value::Null),
                "role": assignment.payload.get("role").cloned().unwrap_or(json!("")),
                "amountVnd": signed, "reversed": cancelled,
            }));
        }
    }
    let attended = attendances
        .iter()
        .filter(|record| {
            uuid_of(&record.payload, "staffId") == Some(staff_id)
                && record
                    .payload
                    .get("checkOutAt")
                    .is_some_and(|v| !v.is_null())
                && parse_datetime(s(&record.payload, "checkInAt"))
                    .is_some_and(|at| at >= starts && at <= ends)
        })
        .count();
    for rule in rules {
        if s(&rule.payload, "kind") != Some("per_shift_fixed") || !b(&rule.payload, "active") {
            continue;
        }
        if uuid_of(&rule.payload, "staffId").is_some_and(|id| id != staff_id) {
            continue;
        }
        let count = i64::try_from(attended).unwrap_or(0);
        if count == 0 {
            continue;
        }
        let amount = count * i(&rule.payload, "fixedAmountVnd");
        total += amount;
        lines.push(json!({ "kind": "per_shift_fixed", "shiftCount": count, "amountVnd": amount, "reversed": false }));
    }
    (lines, total)
}

async fn lock_payroll(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, period_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let mut period = get_scoped(&state, PAYROLL, org_id, period_id).await?;
    if s(&period.payload, "status") == Some("locked") {
        return Err(ApiError::conflict("PAYROLL_LOCKED", "Kỳ lương đã khóa."));
    }
    let starts = require_datetime(&period.payload, "startsAt")?;
    let ends = require_datetime(&period.payload, "endsAt")?;
    let staff_list = org_entities(&state, STAFF, org_id).await?;
    let assignments = org_entities(&state, CREW, org_id).await?;
    let bookings = org_entities(&state, BOOKINGS, org_id).await?;
    let attendances = org_entities(&state, ATTENDANCE, org_id).await?;
    let rules = org_entities(&state, COMP_RULES, org_id).await?;
    let mut slips = Vec::new();
    for staff in &staff_list {
        if let Some(branch) = s(&period.payload, "branchId") {
            if s(&staff.payload, "branchId") != Some(branch) {
                continue;
            }
        }
        let (lines, total) = compute_payslip_lines(
            staff.id,
            &assignments,
            &bookings,
            &attendances,
            &rules,
            starts,
            ends,
        );
        if lines.is_empty() {
            continue;
        }
        let slip = create_entity(&state, PAYSLIPS, Some(org_id), json!({
            "organizationId": org_id, "periodId": period_id, "staffId": staff.id,
            "staffName": s(&staff.payload, "displayName").unwrap_or_default(),
            "userId": staff.payload.get("userId").cloned().unwrap_or(Value::Null),
            "branchId": staff.payload.get("branchId").cloned().unwrap_or(Value::Null),
            "lines": lines, "totalVnd": total, "status": "input_ready",
            "note": "Phiếu đầu vào lương theo quy tắc nhà cung cấp tự cấu hình; chưa gồm thuế/bảo hiểm.",
        })).await?;
        slips.push(entity_view(&slip));
    }
    set(&mut period.payload, "status", json!("locked"));
    set(&mut period.payload, "lockedAt", json!(Utc::now()));
    let period = save_entity(&state, &period).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "payroll.locked",
        PAYROLL,
        period.id,
    )
    .await;
    let mut view = entity_view(&period);
    set(&mut view, "payslips", json!(slips));
    Ok(ok(&request_id.0, view))
}

async fn export_payroll(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, period_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    get_scoped(&state, PAYROLL, org_id, period_id).await?;
    let slips = org_entities(&state, PAYSLIPS, org_id).await?;
    let mut csv = String::from("staff_name,total_vnd,lines\n");
    for slip in slips
        .iter()
        .filter(|slip| uuid_of(&slip.payload, "periodId") == Some(period_id))
    {
        let _ = writeln!(
            csv,
            "\"{}\",{},{}",
            s(&slip.payload, "staffName")
                .unwrap_or_default()
                .replace('"', "\"\""),
            i(&slip.payload, "totalVnd"),
            arr(&slip.payload, "lines").len()
        );
    }
    Ok((
        StatusCode::OK,
        [("content-type", "text/csv; charset=utf-8")],
        csv,
    )
        .into_response())
}

async fn my_payslips(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mine: Vec<MarketplaceEntity> = all(&state, PAYSLIPS)
        .await?
        .into_iter()
        .filter(|slip| uuid_of(&slip.payload, "userId") == Some(principal.user_id))
        .collect();
    Ok(ok(&request_id.0, items_view(&mine)))
}

// ---------------------------------------------------------------------------
// Garment inventory, fitting, handover, cleaning (#79, #80)
// ---------------------------------------------------------------------------

const GARMENT_FIELDS: &[&str] = &[
    "serial",
    "name",
    "kind",
    "size",
    "color",
    "condition",
    "branchId",
    "status",
    "rentalPriceVnd",
    "assetDepositVnd",
    "notes",
];
const GARMENT_STATUSES: &[&str] = &[
    "available",
    "reserved",
    "rented_out",
    "cleaning",
    "alteration",
    "maintenance",
    "retired",
];

async fn list_garments(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut units = org_entities(&state, GARMENTS, org_id).await?;
    if let Some(status) = query_str(&query, "status") {
        units.retain(|e| s(&e.payload, "status") == Some(status));
    }
    if let Some(branch) = query_str(&query, "branchId") {
        units.retain(|e| s(&e.payload, "branchId") == Some(branch));
    }
    Ok(ok(&request_id.0, items_view(&units)))
}

async fn create_garment(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["serial", "name"])?;
    require_enum(
        &body,
        "kind",
        &["dress", "ao_dai", "vest", "other"],
        "dress",
    )?;
    let serial = s(&body, "serial").unwrap_or_default().trim().to_owned();
    let duplicate = org_entities(&state, GARMENTS, org_id)
        .await?
        .into_iter()
        .any(|unit| s(&unit.payload, "serial").unwrap_or_default().trim() == serial);
    if duplicate {
        return Err(ApiError::conflict(
            "SERIAL_DUPLICATE",
            "Mã serial đã tồn tại trong kho của tổ chức.",
        ));
    }
    let mut payload = json!({ "organizationId": org_id, "kind": "dress", "status": "available", "condition": "good", "history": [] });
    merge_patch(&mut payload, &body, GARMENT_FIELDS);
    let resource = create_entity(&state, RESOURCES, Some(org_id), json!({
        "organizationId": org_id, "name": format!("{} ({})", s(&payload, "name").unwrap_or_default(), serial),
        "kind": "dress", "capacity": 1, "bufferBeforeMinutes": 0, "bufferAfterMinutes": 0,
        "workingHours": {}, "active": true,
        "branchId": payload.get("branchId").cloned().unwrap_or(Value::Null),
    })).await?;
    set(&mut payload, "resourceId", json!(resource.id));
    let unit = create_entity(&state, GARMENTS, Some(org_id), payload).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "garment.created",
        GARMENTS,
        unit.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&unit)))
}

async fn patch_garment(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, unit_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(&body, "status", GARMENT_STATUSES, "available")?;
    let mut unit = get_scoped(&state, GARMENTS, org_id, unit_id).await?;
    let old_status = s(&unit.payload, "status").unwrap_or_default().to_owned();
    merge_patch(&mut unit.payload, &body, GARMENT_FIELDS);
    if let Some(new_status) = s(&body, "status") {
        if new_status != old_status {
            let mut history = arr(&unit.payload, "history").to_vec();
            history.push(json!({ "at": Utc::now(), "from": old_status, "to": new_status, "note": s(&body, "historyNote").unwrap_or_default(), "by": principal.user_id }));
            set(&mut unit.payload, "history", json!(history));
        }
    }
    let unit = save_entity(&state, &unit).await?;
    Ok(ok(&request_id.0, entity_view(&unit)))
}

async fn list_fittings(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, FITTINGS, &booking).await?),
    ))
}

async fn create_fitting(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    if let Some(unit_id) = uuid_of(&body, "garmentUnitId") {
        get_scoped(&state, GARMENTS, org_id, unit_id).await?;
    }
    let fitting = create_entity(
        &state,
        FITTINGS,
        Some(org_id),
        json!({
            "organizationId": org_id, "bookingId": booking_id,
            "garmentUnitId": body.get("garmentUnitId").cloned().unwrap_or(Value::Null),
            "startsAt": starts, "endsAt": ends,
            "measurements": body.get("measurements").cloned().unwrap_or(json!({})),
            "alterationNotes": s(&body, "alterationNotes").unwrap_or_default(),
            "status": s(&body, "status").unwrap_or("scheduled"),
            "branchId": body.get("branchId").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&fitting)))
}

async fn list_handovers(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, HANDOVERS, &booking).await?),
    ))
}

/// Checkout a garment: cleaning/alteration/maintenance/rented units are
/// blocked, and the rental interval takes an atomic GĐ3 reservation on
/// the unit's resource so the same dress cannot be double-rented.
async fn create_handover(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let unit_id = uuid_of(&body, "garmentUnitId").ok_or_else(|| {
        ApiError::validation("garmentUnitId", "REQUIRED", "Chưa chọn chiếc váy/áo.")
    })?;
    let mut unit = get_scoped(&state, GARMENTS, org_id, unit_id).await?;
    let status = s(&unit.payload, "status").unwrap_or_default().to_owned();
    if status != "available" {
        return Err(ApiError::conflict("GARMENT_NOT_AVAILABLE", &format!("Váy đang ở trạng thái '{status}' nên không giao được (đang giặt/sửa/bảo trì/đã cho thuê).")));
    }
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let mut reservation_id: Option<Uuid> = None;
    if let Some(resource_id) = uuid_of(&unit.payload, "resourceId") {
        let reservation = MarketplaceEntity {
            kind: RESERVATIONS.to_owned(),
            id: Uuid::new_v4(),
            scope_id: Some(org_id),
            payload: json!({ "organizationId": org_id, "resourceId": resource_id, "bookingId": booking_id, "startsAt": starts, "endsAt": ends, "status": "active" }),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let id = reservation.id;
        if !state
            .store
            .create_reservation_if_free(reservation, resource_id, starts, ends)
            .await?
        {
            return Err(ApiError::conflict(
                "GARMENT_OVERLAP",
                "Váy đã có lịch thuê trùng khoảng giờ này.",
            ));
        }
        reservation_id = Some(id);
    }
    let deposit = if body.get("assetDepositVnd").is_some() {
        i(&body, "assetDepositVnd")
    } else {
        i(&unit.payload, "assetDepositVnd")
    };
    let handover = create_entity(
        &state,
        HANDOVERS,
        Some(org_id),
        json!({
            "organizationId": org_id, "bookingId": booking_id, "garmentUnitId": unit_id,
            "serial": s(&unit.payload, "serial").unwrap_or_default(),
            "startsAt": starts, "endsAt": ends, "status": "checked_out",
            "assetDepositVnd": deposit, "reservationId": reservation_id,
            "checkoutPhotos": body.get("checkoutPhotos").cloned().unwrap_or(json!([])),
            "checkoutNote": s(&body, "checkoutNote").unwrap_or_default(),
            "checklist": body.get("checklist").cloned().unwrap_or(json!([])),
        }),
    )
    .await?;
    set(&mut unit.payload, "status", json!("rented_out"));
    let mut history = arr(&unit.payload, "history").to_vec();
    history.push(json!({ "at": Utc::now(), "from": "available", "to": "rented_out", "note": "Giao váy theo booking", "by": principal.user_id }));
    set(&mut unit.payload, "history", json!(history));
    save_entity(&state, &unit).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "garment.checked_out",
        HANDOVERS,
        handover.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&handover)))
}

/// Return inspection: damage deduction is capped at the asset deposit
/// and needs evidence photos when money is withheld; the unit then
/// goes to cleaning/maintenance/available per inspection outcome.
async fn inspect_handover(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(handover_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut handover = get_entity(&state, HANDOVERS, handover_id).await?;
    let org_id = org_of(&handover)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    if s(&handover.payload, "status") != Some("checked_out") {
        return Err(ApiError::conflict(
            "HANDOVER_STATE",
            "Phiếu giao nhận không còn ở trạng thái đang thuê.",
        ));
    }
    require_enum(
        &body,
        "outcome",
        &["cleaning", "maintenance", "available"],
        "cleaning",
    )?;
    let deduction = i(&body, "damageDeductionVnd").max(0);
    let deposit = i(&handover.payload, "assetDepositVnd");
    if deduction > deposit {
        return Err(ApiError::validation(
            "damageDeductionVnd",
            "EXCEEDS_DEPOSIT",
            "Khấu trừ không vượt quá tiền ký quỹ tài sản.",
        ));
    }
    if deduction > 0 && arr(&body, "evidencePhotos").is_empty() {
        return Err(ApiError::validation(
            "evidencePhotos",
            "REQUIRED",
            "Khấu trừ ký quỹ cần ảnh bằng chứng hư hỏng.",
        ));
    }
    let outcome = s(&body, "outcome").unwrap_or("cleaning").to_owned();
    set(&mut handover.payload, "status", json!("returned"));
    set(&mut handover.payload, "returnedAt", json!(Utc::now()));
    set(
        &mut handover.payload,
        "damageDeductionVnd",
        json!(deduction),
    );
    set(
        &mut handover.payload,
        "depositRefundVnd",
        json!(deposit - deduction),
    );
    set(
        &mut handover.payload,
        "evidencePhotos",
        body.get("evidencePhotos").cloned().unwrap_or(json!([])),
    );
    set(
        &mut handover.payload,
        "inspectNote",
        json!(s(&body, "note").unwrap_or_default()),
    );
    let handover = save_entity(&state, &handover).await?;
    if let Some(reservation_id) = uuid_of(&handover.payload, "reservationId") {
        state.store.release_reservation(reservation_id).await?;
    }
    if let Some(unit_id) = uuid_of(&handover.payload, "garmentUnitId") {
        if let Ok(mut unit) = get_scoped(&state, GARMENTS, org_id, unit_id).await {
            set(&mut unit.payload, "status", json!(outcome));
            let mut history = arr(&unit.payload, "history").to_vec();
            history.push(json!({ "at": Utc::now(), "from": "rented_out", "to": outcome, "note": s(&body, "note").unwrap_or_default(), "by": principal.user_id }));
            set(&mut unit.payload, "history", json!(history));
            save_entity(&state, &unit).await?;
        }
    }
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "garment.returned",
        HANDOVERS,
        handover.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&handover)))
}

// ---------------------------------------------------------------------------
// Equipment / decor / tray-shell inventory (#81)
// ---------------------------------------------------------------------------

const EQUIP_FIELDS: &[&str] = &[
    "serial",
    "name",
    "kind",
    "condition",
    "branchId",
    "status",
    "rentalPriceVnd",
    "assetDepositVnd",
    "maintenanceDueAt",
    "notes",
];

async fn list_equipment(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut units = org_entities(&state, EQUIPMENT, org_id).await?;
    if let Some(status) = query_str(&query, "status") {
        units.retain(|e| s(&e.payload, "status") == Some(status));
    }
    Ok(ok(&request_id.0, items_view(&units)))
}

async fn create_equipment(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["serial", "name"])?;
    require_enum(
        &body,
        "kind",
        &["equipment", "decor", "tray_shell", "other"],
        "equipment",
    )?;
    let serial = s(&body, "serial").unwrap_or_default().trim().to_owned();
    if org_entities(&state, EQUIPMENT, org_id)
        .await?
        .into_iter()
        .any(|u| s(&u.payload, "serial").unwrap_or_default().trim() == serial)
    {
        return Err(ApiError::conflict(
            "SERIAL_DUPLICATE",
            "Mã serial thiết bị đã tồn tại.",
        ));
    }
    let mut payload = json!({ "organizationId": org_id, "kind": "equipment", "status": "available", "condition": "good", "history": [] });
    merge_patch(&mut payload, &body, EQUIP_FIELDS);
    let resource = create_entity(&state, RESOURCES, Some(org_id), json!({
        "organizationId": org_id, "name": format!("{} ({})", s(&payload, "name").unwrap_or_default(), serial),
        "kind": "equipment", "capacity": 1, "bufferBeforeMinutes": 0, "bufferAfterMinutes": 0,
        "workingHours": {}, "active": true,
        "branchId": payload.get("branchId").cloned().unwrap_or(Value::Null),
    })).await?;
    set(&mut payload, "resourceId", json!(resource.id));
    let unit = create_entity(&state, EQUIPMENT, Some(org_id), payload).await?;
    Ok(created(&request_id.0, entity_view(&unit)))
}

async fn patch_equipment(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, unit_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(
        &body,
        "status",
        &["available", "rented_out", "maintenance", "retired"],
        "available",
    )?;
    let mut unit = get_scoped(&state, EQUIPMENT, org_id, unit_id).await?;
    merge_patch(&mut unit.payload, &body, EQUIP_FIELDS);
    if s(&body, "status") == Some("maintenance") {
        let mut history = arr(&unit.payload, "history").to_vec();
        history.push(json!({ "at": Utc::now(), "to": "maintenance", "note": s(&body, "historyNote").unwrap_or_default(), "by": principal.user_id }));
        set(&mut unit.payload, "history", json!(history));
    }
    let unit = save_entity(&state, &unit).await?;
    Ok(ok(&request_id.0, entity_view(&unit)))
}

async fn list_equip_rentals(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, EQUIP_RENTALS, org_id).await?),
    ))
}

async fn create_equip_rental(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let unit_id = uuid_of(&body, "equipmentUnitId").ok_or_else(|| {
        ApiError::validation("equipmentUnitId", "REQUIRED", "Chưa chọn thiết bị.")
    })?;
    let mut unit = get_scoped(&state, EQUIPMENT, org_id, unit_id).await?;
    if s(&unit.payload, "status") != Some("available") {
        return Err(ApiError::conflict(
            "EQUIPMENT_NOT_AVAILABLE",
            "Thiết bị không sẵn sàng cho thuê (đang thuê/bảo trì).",
        ));
    }
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let mut reservation_id: Option<Uuid> = None;
    if let Some(resource_id) = uuid_of(&unit.payload, "resourceId") {
        let reservation = MarketplaceEntity {
            kind: RESERVATIONS.to_owned(),
            id: Uuid::new_v4(),
            scope_id: Some(org_id),
            payload: json!({ "organizationId": org_id, "resourceId": resource_id, "bookingId": body.get("bookingId").cloned().unwrap_or(Value::Null), "startsAt": starts, "endsAt": ends, "status": "active" }),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let id = reservation.id;
        if !state
            .store
            .create_reservation_if_free(reservation, resource_id, starts, ends)
            .await?
        {
            return Err(ApiError::conflict(
                "EQUIPMENT_OVERLAP",
                "Thiết bị đã có lịch thuê trùng giờ.",
            ));
        }
        reservation_id = Some(id);
    }
    let rental = create_entity(&state, EQUIP_RENTALS, Some(org_id), json!({
        "organizationId": org_id, "equipmentUnitId": unit_id,
        "bookingId": body.get("bookingId").cloned().unwrap_or(Value::Null),
        "startsAt": starts, "endsAt": ends, "status": "checked_out",
        "assetDepositVnd": if body.get("assetDepositVnd").is_some() { i(&body, "assetDepositVnd") } else { i(&unit.payload, "assetDepositVnd") },
        "reservationId": reservation_id,
        "handoverChecklist": body.get("handoverChecklist").cloned().unwrap_or(json!([])),
        "handoverPhotos": body.get("handoverPhotos").cloned().unwrap_or(json!([])),
    })).await?;
    set(&mut unit.payload, "status", json!("rented_out"));
    save_entity(&state, &unit).await?;
    Ok(created(&request_id.0, entity_view(&rental)))
}

async fn return_equip_rental(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(rental_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut rental = get_entity(&state, EQUIP_RENTALS, rental_id).await?;
    let org_id = org_of(&rental)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    if s(&rental.payload, "status") != Some("checked_out") {
        return Err(ApiError::conflict(
            "RENTAL_STATE",
            "Phiếu thuê không còn ở trạng thái đang thuê.",
        ));
    }
    require_enum(&body, "outcome", &["available", "maintenance"], "available")?;
    let deduction = i(&body, "damageDeductionVnd").max(0);
    let deposit = i(&rental.payload, "assetDepositVnd");
    if deduction > deposit {
        return Err(ApiError::validation(
            "damageDeductionVnd",
            "EXCEEDS_DEPOSIT",
            "Khấu trừ không vượt quá ký quỹ.",
        ));
    }
    set(&mut rental.payload, "status", json!("returned"));
    set(&mut rental.payload, "returnedAt", json!(Utc::now()));
    set(&mut rental.payload, "damageDeductionVnd", json!(deduction));
    set(
        &mut rental.payload,
        "depositRefundVnd",
        json!(deposit - deduction),
    );
    set(
        &mut rental.payload,
        "returnChecklist",
        body.get("returnChecklist").cloned().unwrap_or(json!([])),
    );
    let rental = save_entity(&state, &rental).await?;
    if let Some(reservation_id) = uuid_of(&rental.payload, "reservationId") {
        state.store.release_reservation(reservation_id).await?;
    }
    if let Some(unit_id) = uuid_of(&rental.payload, "equipmentUnitId") {
        if let Ok(mut unit) = get_scoped(&state, EQUIPMENT, org_id, unit_id).await {
            set(
                &mut unit.payload,
                "status",
                json!(s(&body, "outcome").unwrap_or("available")),
            );
            save_entity(&state, &unit).await?;
        }
    }
    Ok(ok(&request_id.0, entity_view(&rental)))
}

// ---------------------------------------------------------------------------
// Studio workflow (#82-#84)
// ---------------------------------------------------------------------------

async fn get_photo_session(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    match booking_singleton(&state, PHOTO_SESSIONS, &booking).await? {
        Some(session) => Ok(ok(&request_id.0, entity_view(&session))),
        None => Ok(ok(
            &request_id.0,
            json!({ "bookingId": booking_id, "status": "not_started", "shotList": [], "ingestChecklist": [] }),
        )),
    }
}

async fn put_photo_session(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(
        &body,
        "status",
        &[
            "scheduled",
            "shooting",
            "ingesting",
            "backed_up",
            "proofing",
            "retouching",
            "delivered",
        ],
        "scheduled",
    )?;
    let existing = booking_singleton(&state, PHOTO_SESSIONS, &booking).await?;
    let mut payload = existing.map_or_else(|| json!({ "organizationId": org_id }), |e| e.payload);
    merge_patch(
        &mut payload,
        &body,
        &[
            "startsAt",
            "endsAt",
            "location",
            "shotList",
            "status",
            "selectionDeadline",
            "branchId",
            "notes",
        ],
    );
    if let Some(checklist) = body.get("ingestChecklist") {
        set(&mut payload, "ingestChecklist", checklist.clone());
        // Backup gate: every ingest item done (card ingested, two
        // copies, checksum verified) before the session may be marked
        // backed_up/proofing.
        let items = checklist.as_array().cloned().unwrap_or_default();
        let all_done = !items.is_empty() && items.iter().all(|item| b(item, "done"));
        set(&mut payload, "backupComplete", json!(all_done));
    }
    if matches!(s(&payload, "status"), Some("backed_up" | "proofing"))
        && !b(&payload, "backupComplete")
    {
        return Err(ApiError::conflict(
            "BACKUP_INCOMPLETE",
            "Chưa hoàn thành checklist ingest/sao lưu/checksum nên chưa chuyển trạng thái được.",
        ));
    }
    let session = upsert_booking_singleton(&state, PHOTO_SESSIONS, &booking, payload).await?;
    Ok(ok(&request_id.0, entity_view(&session)))
}

async fn publish_gallery(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let photos = arr(&body, "photos");
    if photos.is_empty() {
        return Err(ApiError::validation(
            "photos",
            "REQUIRED",
            "Gallery cần ít nhất một ảnh.",
        ));
    }
    let mut normalized = Vec::new();
    for (index, photo) in photos.iter().enumerate() {
        let url = s(photo, "url").unwrap_or_default().trim().to_owned();
        if url.is_empty() {
            return Err(ApiError::validation(
                "photos",
                "INVALID_VALUE",
                "Mỗi ảnh cần đường dẫn.",
            ));
        }
        normalized.push(json!({
            "id": s(photo, "id").map_or_else(|| format!("photo-{}", index + 1), str::to_owned),
            "url": url, "caption": s(photo, "caption").unwrap_or_default(),
            "watermark": photo.get("watermark").and_then(Value::as_bool).unwrap_or(true),
        }));
    }
    let token = format!("gal_{}", Uuid::new_v4().simple());
    let expires_days = i(&body, "expiresInDays");
    let expires_at = Utc::now() + Duration::days(if expires_days > 0 { expires_days } else { 30 });
    let gallery = upsert_booking_singleton(&state, GALLERIES, &booking, json!({
        "organizationId": org_id, "bookingId": booking_id,
        "tokenHash": hash_token(&token), "expiresAt": expires_at,
        "photos": normalized,
        "includedSelectionCount": i(&body, "includedSelectionCount").max(0),
        "maxSelectionCount": body.get("maxSelectionCount").cloned().unwrap_or(Value::Null),
        "extraPhotoPriceVnd": body.get("extraPhotoPriceVnd").cloned().unwrap_or(Value::Null),
        "selection": [], "comments": {}, "selectionSubmittedAt": null,
        "retentionDays": if i(&body, "retentionDays") > 0 { i(&body, "retentionDays") } else { 365 },
        "status": "published",
    })).await?;
    let mut view = entity_view(&gallery);
    set(&mut view, "galleryToken", json!(token));
    set(&mut view, "galleryPath", json!(format!("/gallery/{token}")));
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "gallery.published",
        GALLERIES,
        gallery.id,
    )
    .await;
    Ok(created(&request_id.0, view))
}

async fn get_booking_gallery(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    match booking_singleton(&state, GALLERIES, &booking).await? {
        Some(gallery) => Ok(ok(&request_id.0, entity_view(&gallery))),
        None => Err(ApiError::not_found()),
    }
}

async fn gallery_by_token(state: &AppState, token: &str) -> ApiResult<MarketplaceEntity> {
    let hash = hash_token(token);
    let gallery = all(state, GALLERIES)
        .await?
        .into_iter()
        .find(|g| s(&g.payload, "tokenHash") == Some(hash.as_str()))
        .ok_or_else(ApiError::not_found)?;
    if parse_datetime(s(&gallery.payload, "expiresAt")).is_some_and(|exp| exp < Utc::now()) {
        return Err(ApiError::conflict(
            "GALLERY_EXPIRED",
            "Link gallery đã hết hạn; liên hệ studio để được cấp lại.",
        ));
    }
    Ok(gallery)
}

async fn public_gallery(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let gallery = gallery_by_token(&state, &token).await?;
    Ok(ok(&request_id.0, entity_view(&gallery)))
}

/// Couple selection: ids must exist in the gallery, the hard cap (when
/// configured) is enforced, and photos beyond the package's included
/// count are priced only from the vendor-configured extra-photo price.
async fn public_selection(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut gallery = gallery_by_token(&state, &token).await?;
    let selected: Vec<String> = arr(&body, "selectedPhotoIds")
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let known: Vec<String> = arr(&gallery.payload, "photos")
        .iter()
        .filter_map(|p| s(p, "id").map(str::to_owned))
        .collect();
    if selected.iter().any(|id| !known.contains(id)) {
        return Err(ApiError::validation(
            "selectedPhotoIds",
            "INVALID_VALUE",
            "Có ảnh không thuộc gallery này.",
        ));
    }
    let count = i64::try_from(selected.len()).unwrap_or(0);
    if let Some(max) = gallery
        .payload
        .get("maxSelectionCount")
        .and_then(Value::as_i64)
    {
        if count > max {
            return Err(ApiError::validation(
                "selectedPhotoIds",
                "SELECTION_LIMIT",
                &format!("Gói cho phép chọn tối đa {max} ảnh."),
            ));
        }
    }
    let included = i(&gallery.payload, "includedSelectionCount");
    let extra_count = (count - included).max(0);
    let extra_price = gallery
        .payload
        .get("extraPhotoPriceVnd")
        .and_then(Value::as_i64);
    if extra_count > 0 && extra_price.is_none() {
        return Err(ApiError::validation("selectedPhotoIds", "SELECTION_LIMIT", &format!("Gói gồm {included} ảnh; studio chưa cấu hình giá ảnh thêm nên chưa chọn vượt được.")));
    }
    let extra_charge = extra_count * extra_price.unwrap_or(0);
    set(&mut gallery.payload, "selection", json!(selected));
    set(
        &mut gallery.payload,
        "comments",
        body.get("comments").cloned().unwrap_or(json!({})),
    );
    set(&mut gallery.payload, "selectedCount", json!(count));
    set(&mut gallery.payload, "extraCount", json!(extra_count));
    set(&mut gallery.payload, "extraChargeVnd", json!(extra_charge));
    set(
        &mut gallery.payload,
        "selectionSubmittedAt",
        json!(Utc::now()),
    );
    let gallery = save_entity(&state, &gallery).await?;
    Ok(ok(&request_id.0, entity_view(&gallery)))
}

async fn list_retouch(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, RETOUCH, &booking).await?),
    ))
}

async fn create_retouch(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let job = create_entity(&state, RETOUCH, Some(org_id), json!({
        "organizationId": org_id, "bookingId": booking_id,
        "photoIds": body.get("photoIds").cloned().unwrap_or(json!([])),
        "assigneeStaffId": body.get("assigneeStaffId").cloned().unwrap_or(Value::Null),
        "round": 1, "status": "in_progress",
        "history": [{ "at": Utc::now(), "action": "created", "note": s(&body, "notes").unwrap_or_default() }],
        "dueAt": body.get("dueAt").cloned().unwrap_or(Value::Null),
    })).await?;
    Ok(created(&request_id.0, entity_view(&job)))
}

async fn review_retouch(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(job_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut job = get_entity(&state, RETOUCH, job_id).await?;
    let org_id = org_of(&job)?;
    let booking_id = uuid_of(&job.payload, "bookingId").ok_or_else(ApiError::not_found)?;
    load_booking(&state, &principal, booking_id, false).await?;
    require_enum(
        &body,
        "decision",
        &["approved", "changes_requested"],
        "approved",
    )?;
    let decision = s(&body, "decision").unwrap_or("approved").to_owned();
    let mut history = arr(&job.payload, "history").to_vec();
    history.push(json!({ "at": Utc::now(), "action": decision, "note": s(&body, "note").unwrap_or_default(), "by": principal.user_id, "round": i(&job.payload, "round") }));
    set(&mut job.payload, "history", json!(history));
    if decision == "approved" {
        set(&mut job.payload, "status", json!("approved"));
        set(&mut job.payload, "approvedAt", json!(Utc::now()));
    } else {
        set(&mut job.payload, "status", json!("in_progress"));
        let next_round = i(&job.payload, "round") + 1;
        set(&mut job.payload, "round", json!(next_round));
    }
    let _ = org_id;
    let job = save_entity(&state, &job).await?;
    Ok(ok(&request_id.0, entity_view(&job)))
}

async fn list_albums(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, ALBUMS, &booking).await?),
    ))
}

async fn create_album(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let version = booking_entities(&state, ALBUMS, &booking)
        .await?
        .iter()
        .map(|a| i(&a.payload, "version"))
        .max()
        .unwrap_or(0)
        + 1;
    let album = create_entity(&state, ALBUMS, Some(org_id), json!({
        "organizationId": org_id, "bookingId": booking_id, "version": version,
        "designUrl": s(&body, "designUrl").unwrap_or_default(),
        "pageCount": i(&body, "pageCount"), "sizeLabel": s(&body, "sizeLabel").unwrap_or_default(),
        "printOrder": body.get("printOrder").cloned().unwrap_or(Value::Null),
        "status": "awaiting_approval", "approvedAt": null,
    })).await?;
    Ok(created(&request_id.0, entity_view(&album)))
}

async fn approve_album(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(album_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mut album = get_entity(&state, ALBUMS, album_id).await?;
    let booking_id = uuid_of(&album.payload, "bookingId").ok_or_else(ApiError::not_found)?;
    load_booking(&state, &principal, booking_id, false).await?;
    set(&mut album.payload, "status", json!("approved_for_print"));
    set(&mut album.payload, "approvedAt", json!(Utc::now()));
    set(&mut album.payload, "approvedBy", json!(principal.user_id));
    let album = save_entity(&state, &album).await?;
    Ok(ok(&request_id.0, entity_view(&album)))
}

async fn list_deliveries(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, DELIVERIES, &booking).await?),
    ))
}

async fn create_delivery(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(&body, "kind", &["files", "album", "prints", "raw"], "files")?;
    let expires_days = i(&body, "expiresInDays");
    let delivery = create_entity(&state, DELIVERIES, Some(org_id), json!({
        "organizationId": org_id, "bookingId": booking_id,
        "kind": s(&body, "kind").unwrap_or("files"),
        "downloadUrl": s(&body, "downloadUrl").unwrap_or_default(),
        "expiresAt": Utc::now() + Duration::days(if expires_days > 0 { expires_days } else { 30 }),
        "retentionDays": if i(&body, "retentionDays") > 0 { i(&body, "retentionDays") } else { 365 },
        "status": "delivered", "deliveredAt": Utc::now(),
        "note": s(&body, "note").unwrap_or_default(),
    })).await?;
    if let Some(couple_id) = uuid_of(&booking.payload, "coupleUserId") {
        let _ = notifications::notify(
            &state,
            couple_id,
            Some(org_id),
            "delivery_ready",
            &[("detail", "Studio đã giao file/album cho bạn.")],
        )
        .await;
    }
    Ok(created(&request_id.0, entity_view(&delivery)))
}

// ---------------------------------------------------------------------------
// Venue / restaurant (#85, #86)
// ---------------------------------------------------------------------------

const HALL_FIELDS: &[&str] = &[
    "name",
    "branchId",
    "capacityTables",
    "capacityGuests",
    "layoutNote",
    "status",
    "shifts",
];

async fn list_halls(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, HALLS, org_id).await?),
    ))
}

async fn create_hall(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["name"])?;
    let mut payload = json!({ "organizationId": org_id, "status": "active", "shifts": [] });
    merge_patch(&mut payload, &body, HALL_FIELDS);
    let resource = create_entity(
        &state,
        RESOURCES,
        Some(org_id),
        json!({
            "organizationId": org_id, "name": s(&payload, "name").unwrap_or_default(),
            "kind": "hall", "capacity": i(&payload, "capacityGuests"),
            "bufferBeforeMinutes": 0, "bufferAfterMinutes": 0, "workingHours": {}, "active": true,
            "branchId": payload.get("branchId").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    set(&mut payload, "resourceId", json!(resource.id));
    let hall = create_entity(&state, HALLS, Some(org_id), payload).await?;
    Ok(created(&request_id.0, entity_view(&hall)))
}

async fn patch_hall(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, hall_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut hall = get_scoped(&state, HALLS, org_id, hall_id).await?;
    merge_patch(&mut hall.payload, &body, HALL_FIELDS);
    let hall = save_entity(&state, &hall).await?;
    Ok(ok(&request_id.0, entity_view(&hall)))
}

fn banquet_defaults(booking: &MarketplaceEntity) -> Value {
    json!({
        "organizationId": booking.scope_id, "bookingId": booking.id,
        "hallId": null, "menu": [], "menuNote": "",
        "tablesMinimum": 0, "tablesExpected": 0, "tablesGuaranteed": 0,
        "tablesReserve": 0, "tablesActual": null, "seatsPerTable": 10,
        "tableCountDeadline": null, "status": "draft",
    })
}

async fn get_banquet(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    match booking_singleton(&state, BANQUETS, &booking).await? {
        Some(detail) => Ok(ok(&request_id.0, entity_view(&detail))),
        None => Ok(ok(&request_id.0, banquet_defaults(&booking))),
    }
}

async fn patch_banquet(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    let org_id = org_of(&booking)?;
    let is_vendor = principal.role_in_org(org_id).is_some();
    if !is_vendor && !is_admin(&principal) {
        // Couple may only confirm menu/table wishes, not venue internals.
        let allowed = ["menu", "menuNote", "tablesExpected"];
        if body
            .as_object()
            .is_some_and(|o| o.keys().any(|k| !allowed.contains(&k.as_str())))
        {
            return Err(ApiError::forbidden());
        }
    }
    let existing = booking_singleton(&state, BANQUETS, &booking).await?;
    let mut payload = existing.map_or_else(|| banquet_defaults(&booking), |e| e.payload);
    merge_patch(
        &mut payload,
        &body,
        &[
            "hallId",
            "menu",
            "menuNote",
            "tablesMinimum",
            "tablesExpected",
            "tablesGuaranteed",
            "tablesReserve",
            "tablesActual",
            "seatsPerTable",
            "tableCountDeadline",
            "status",
            "branchId",
        ],
    );
    // Table-count invariants: minimum <= guaranteed <= reserve, and a
    // guaranteed count below the hall minimum is a contract breach.
    let (minimum, guaranteed, reserve) = (
        i(&payload, "tablesMinimum"),
        i(&payload, "tablesGuaranteed"),
        i(&payload, "tablesReserve"),
    );
    if guaranteed > 0 && guaranteed < minimum {
        return Err(ApiError::validation(
            "tablesGuaranteed",
            "BELOW_MINIMUM",
            "Số bàn bảo đảm không thấp hơn số bàn tối thiểu của sảnh.",
        ));
    }
    if reserve > 0 && reserve < guaranteed {
        return Err(ApiError::validation(
            "tablesReserve",
            "INVALID_VALUE",
            "Số bàn dự phòng không thấp hơn số bàn bảo đảm.",
        ));
    }
    if let Some(hall_id) = uuid_of(&payload, "hallId") {
        if let Ok(hall) = get_scoped(&state, HALLS, org_id, hall_id).await {
            let capacity = i(&hall.payload, "capacityTables");
            if capacity > 0 && reserve.max(guaranteed) > capacity {
                return Err(ApiError::validation(
                    "tablesReserve",
                    "EXCEEDS_HALL",
                    "Số bàn vượt sức chứa của sảnh.",
                ));
            }
        }
    }
    let detail = upsert_booking_singleton(&state, BANQUETS, &booking, payload).await?;
    Ok(ok(&request_id.0, entity_view(&detail)))
}

/// Sync expected/guaranteed/reserve tables from the couple's seating
/// scenarios (#23): RSVP households of the booking's wedding project.
async fn sync_seating(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let project_id =
        uuid_of(&booking.payload, "weddingProjectId").ok_or_else(ApiError::not_found)?;
    let event_id = uuid_of(&body, "eventId");
    let seats = i(&body, "seatsPerTable").max(1);
    let households = state
        .store
        .planning_entities("guest_households", project_id)
        .await?;
    let (mut attending, mut pending) = (0_i64, 0_i64);
    for household in &households {
        let payload = &household.payload;
        if b(payload, "deleted") {
            continue;
        }
        if let Some(event_id) = event_id {
            let invited = arr(payload, "eventIds")
                .iter()
                .any(|v| v.as_str() == Some(&event_id.to_string()));
            if !invited {
                continue;
            }
        }
        let rsvp_status = arr(payload, "rsvps")
            .iter()
            .find(|r| event_id.is_none_or(|eid| s(r, "eventId") == Some(&eid.to_string())))
            .and_then(|r| s(r, "status").map(str::to_owned));
        match rsvp_status.as_deref() {
            Some("attending") => attending += i(payload, "invitedCount").max(1),
            Some("declined") => {}
            _ => pending += i(payload, "invitedCount").max(1),
        }
    }
    let tables = |people: i64| (people + seats - 1) / seats;
    let existing = booking_singleton(&state, BANQUETS, &booking).await?;
    let mut payload = existing.map_or_else(|| banquet_defaults(&booking), |e| e.payload);
    let minimum_tables = i(&payload, "tablesMinimum");
    let guaranteed_tables = tables(attending + (pending + 1) / 2).max(minimum_tables);
    set(&mut payload, "seatsPerTable", json!(seats));
    set(&mut payload, "tablesExpected", json!(tables(attending)));
    set(
        &mut payload,
        "tablesGuaranteed",
        json!(tables(attending + (pending + 1) / 2).max(minimum_tables)),
    );
    set(
        &mut payload,
        "tablesReserve",
        json!(tables(attending + pending).max(guaranteed_tables)),
    );
    set(&mut payload, "seatingSyncedAt", json!(Utc::now()));
    set(
        &mut payload,
        "seatingBasis",
        json!({ "attending": attending, "pending": pending, "eventId": event_id }),
    );
    let detail = upsert_booking_singleton(&state, BANQUETS, &booking, payload).await?;
    Ok(ok(&request_id.0, entity_view(&detail)))
}

async fn list_tastings(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, TASTINGS, &booking).await?),
    ))
}

async fn create_tasting(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let tasting = create_entity(
        &state,
        TASTINGS,
        Some(org_id),
        json!({
            "organizationId": org_id, "bookingId": booking_id, "startsAt": starts, "endsAt": ends,
            "dishes": body.get("dishes").cloned().unwrap_or(json!([])),
            "feedback": s(&body, "feedback").unwrap_or_default(),
            "status": s(&body, "status").unwrap_or("scheduled"),
            "branchId": body.get("branchId").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&tasting)))
}

/// BEO (#86): one operating sheet for sales/kitchen/service/decor,
/// generated from booking + banquet detail + confirmed onsite extras
/// (#70), then editable by the vendor.
async fn build_beo(state: &AppState, booking: &MarketplaceEntity) -> ApiResult<Value> {
    let banquet = booking_singleton(state, BANQUETS, booking)
        .await?
        .map_or_else(|| banquet_defaults(booking), |e| entity_view(&e));
    let extras = arr(&booking.payload, "extras").to_vec();
    let extras_total: i64 = extras
        .iter()
        .filter(|extra| s(extra, "status") == Some("confirmed"))
        .map(|extra| i(extra, "amountVnd"))
        .sum();
    let crew = booking_entities(state, CREW, booking).await?;
    Ok(json!({
        "organizationId": booking.scope_id, "bookingId": booking.id,
        "eventStartsAt": booking.payload.get("startsAt").cloned().unwrap_or(Value::Null),
        "eventEndsAt": booking.payload.get("endsAt").cloned().unwrap_or(Value::Null),
        "location": booking.payload.get("location").cloned().unwrap_or(json!("")),
        "hallId": banquet.get("hallId").cloned().unwrap_or(Value::Null),
        "menu": banquet.get("menu").cloned().unwrap_or(json!([])),
        "tables": {
            "minimum": i(&banquet, "tablesMinimum"), "expected": i(&banquet, "tablesExpected"),
            "guaranteed": i(&banquet, "tablesGuaranteed"), "reserve": i(&banquet, "tablesReserve"),
            "actual": banquet.get("tablesActual").cloned().unwrap_or(Value::Null),
            "seatsPerTable": i(&banquet, "seatsPerTable"),
        },
        "extras": extras, "confirmedExtrasTotalVnd": extras_total,
        "crew": crew.iter().map(entity_view).collect::<Vec<_>>(),
        "timeline": [], "contacts": [], "layoutNote": "", "status": "draft",
    }))
}

async fn get_beo(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    match booking_singleton(&state, BEOS, &booking).await? {
        Some(beo) => {
            // Refresh live sections (tables/extras) on every read so
            // the sheet never disagrees with banquet detail or extras.
            let fresh = build_beo(&state, &booking).await?;
            let mut view = entity_view(&beo);
            for key in [
                "tables",
                "menu",
                "extras",
                "confirmedExtrasTotalVnd",
                "crew",
            ] {
                set(
                    &mut view,
                    key,
                    fresh.get(key).cloned().unwrap_or(Value::Null),
                );
            }
            Ok(ok(&request_id.0, view))
        }
        None => Ok(ok(&request_id.0, build_beo(&state, &booking).await?)),
    }
}

async fn put_beo(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut payload = build_beo(&state, &booking).await?;
    if let Some(existing) = booking_singleton(&state, BEOS, &booking).await? {
        payload = existing.payload;
    }
    merge_patch(
        &mut payload,
        &body,
        &[
            "timeline",
            "contacts",
            "layoutNote",
            "status",
            "notes",
            "branchId",
        ],
    );
    let beo = upsert_booking_singleton(&state, BEOS, &booking, payload).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "beo.updated",
        BEOS,
        beo.id,
    )
    .await;
    Ok(ok(&request_id.0, entity_view(&beo)))
}

// ---------------------------------------------------------------------------
// Makeup (#87), wedding car (#88), tráp (#89)
// ---------------------------------------------------------------------------

async fn list_makeup_subjects(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, MAKEUP_SUBJECTS, &booking).await?),
    ))
}

async fn create_makeup_subject(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    let org_id = org_of(&booking)?;
    require_fields(&body, &["subjectName"])?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    // One artist cannot do two faces at once.
    if let Some(artist_id) = uuid_of(&body, "artistStaffId") {
        for subject in org_entities(&state, MAKEUP_SUBJECTS, org_id).await? {
            if uuid_of(&subject.payload, "artistStaffId") != Some(artist_id) {
                continue;
            }
            if let (Some(a_start), Some(a_end)) = (
                parse_datetime(s(&subject.payload, "startsAt")),
                parse_datetime(s(&subject.payload, "endsAt")),
            ) {
                if overlaps(starts, ends, a_start, a_end) {
                    return Err(ApiError::conflict(
                        "MAKEUP_OVERLAP",
                        "Makeup artist đã có khuôn mặt trùng giờ.",
                    ));
                }
            }
        }
    }
    let subject = create_entity(
        &state,
        MAKEUP_SUBJECTS,
        Some(org_id),
        json!({
            "organizationId": org_id, "bookingId": booking_id,
            "subjectName": s(&body, "subjectName").unwrap_or_default(),
            "service": s(&body, "service").unwrap_or_default(),
            "artistStaffId": body.get("artistStaffId").cloned().unwrap_or(Value::Null),
            "assistantStaffId": body.get("assistantStaffId").cloned().unwrap_or(Value::Null),
            "startsAt": starts, "endsAt": ends,
            "allergies": s(&body, "allergies").unwrap_or_default(),
            "toneNote": s(&body, "toneNote").unwrap_or_default(),
            "touchUpAt": body.get("touchUpAt").cloned().unwrap_or(Value::Null),
            "travelNote": s(&body, "travelNote").unwrap_or_default(),
            "status": "scheduled",
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&subject)))
}

async fn list_makeup_trials(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, MAKEUP_TRIALS, &booking).await?),
    ))
}

async fn create_makeup_trial(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let (starts, ends) = require_interval(&body, "startsAt", "endsAt")?;
    let trial = create_entity(
        &state,
        MAKEUP_TRIALS,
        Some(org_id),
        json!({
            "organizationId": org_id, "bookingId": booking_id, "startsAt": starts, "endsAt": ends,
            "subjectName": s(&body, "subjectName").unwrap_or_default(),
            "artistStaffId": body.get("artistStaffId").cloned().unwrap_or(Value::Null),
            "toneNote": s(&body, "toneNote").unwrap_or_default(),
            "allergies": s(&body, "allergies").unwrap_or_default(),
            "products": body.get("products").cloned().unwrap_or(json!([])),
            "finalLookPhotos": body.get("finalLookPhotos").cloned().unwrap_or(json!([])),
            "status": s(&body, "status").unwrap_or("scheduled"),
            "branchId": body.get("branchId").cloned().unwrap_or(Value::Null),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&trial)))
}

const VEHICLE_FIELDS: &[&str] = &[
    "name", "plate", "kind", "seats", "branchId", "status", "notes",
];

async fn list_vehicles(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, VEHICLES, org_id).await?),
    ))
}

async fn create_vehicle(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["name", "plate"])?;
    let mut payload = json!({ "organizationId": org_id, "status": "active" });
    merge_patch(&mut payload, &body, VEHICLE_FIELDS);
    let resource = create_entity(&state, RESOURCES, Some(org_id), json!({
        "organizationId": org_id, "name": format!("{} ({})", s(&payload, "name").unwrap_or_default(), s(&payload, "plate").unwrap_or_default()),
        "kind": "car", "capacity": i(&payload, "seats"), "bufferBeforeMinutes": 0, "bufferAfterMinutes": 0,
        "workingHours": {}, "active": true,
        "branchId": payload.get("branchId").cloned().unwrap_or(Value::Null),
    })).await?;
    set(&mut payload, "resourceId", json!(resource.id));
    let vehicle = create_entity(&state, VEHICLES, Some(org_id), payload).await?;
    Ok(created(&request_id.0, entity_view(&vehicle)))
}

async fn patch_vehicle(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, vehicle_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut vehicle = get_scoped(&state, VEHICLES, org_id, vehicle_id).await?;
    merge_patch(&mut vehicle.payload, &body, VEHICLE_FIELDS);
    let vehicle = save_entity(&state, &vehicle).await?;
    Ok(ok(&request_id.0, entity_view(&vehicle)))
}

/// Overtime from vendor-configured included km/hours and rates.
fn transport_overtime(payload: &Value) -> (f64, f64, i64) {
    let extra_km = (f(payload, "actualKm") - f(payload, "includedKm")).max(0.0);
    let extra_hours = (f(payload, "actualHours") - f(payload, "includedHours")).max(0.0);
    let amount = money_from_float(
        extra_km * money_to_float(i(payload, "extraKmRateVnd"))
            + extra_hours * money_to_float(i(payload, "extraHourRateVnd")),
    );
    (extra_km, extra_hours, amount)
}

async fn get_transport(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    match booking_singleton(&state, TRANSPORT, &booking).await? {
        Some(detail) => Ok(ok(&request_id.0, entity_view(&detail))),
        None => Ok(ok(
            &request_id.0,
            json!({ "bookingId": booking_id, "route": [], "overtimeVnd": 0 }),
        )),
    }
}

async fn patch_transport(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    let existing = booking_singleton(&state, TRANSPORT, &booking).await?;
    let mut payload = existing.map_or_else(
        || json!({ "organizationId": org_id, "route": [] }),
        |e| e.payload,
    );
    merge_patch(
        &mut payload,
        &body,
        &[
            "vehicleId",
            "driverStaffId",
            "driverName",
            "plate",
            "route",
            "includedKm",
            "includedHours",
            "actualKm",
            "actualHours",
            "extraKmRateVnd",
            "extraHourRateVnd",
            "startsAt",
            "endsAt",
            "notes",
            "branchId",
        ],
    );
    if let Some(vehicle_id) = uuid_of(&payload, "vehicleId") {
        if let Ok(vehicle) = get_scoped(&state, VEHICLES, org_id, vehicle_id).await {
            if s(&payload, "plate").unwrap_or_default().is_empty() {
                set(
                    &mut payload,
                    "plate",
                    json!(s(&vehicle.payload, "plate").unwrap_or_default()),
                );
            }
        }
    }
    let (extra_km, extra_hours, overtime) = transport_overtime(&payload);
    set(&mut payload, "extraKm", json!(extra_km));
    set(&mut payload, "extraHours", json!(extra_hours));
    set(&mut payload, "overtimeVnd", json!(overtime));
    let detail = upsert_booking_singleton(&state, TRANSPORT, &booking, payload).await?;
    Ok(ok(&request_id.0, entity_view(&detail)))
}

async fn get_tray_set(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    match booking_singleton(&state, TRAY_SETS, &booking).await? {
        Some(set_entity) => Ok(ok(&request_id.0, entity_view(&set_entity))),
        None => Ok(ok(
            &request_id.0,
            json!({ "bookingId": booking_id, "items": [], "carrierTeam": [] }),
        )),
    }
}

async fn put_tray_set(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(
        &body,
        "region",
        &["bac", "trung", "nam", "custom"],
        "custom",
    )?;
    let existing = booking_singleton(&state, TRAY_SETS, &booking).await?;
    let mut payload = existing.map_or_else(
        || json!({ "organizationId": org_id, "items": [], "carrierTeam": [] }),
        |e| e.payload,
    );
    merge_patch(
        &mut payload,
        &body,
        &[
            "region",
            "items",
            "carrierTeam",
            "shellCount",
            "assetDepositVnd",
            "notes",
            "branchId",
        ],
    );
    let set_entity = upsert_booking_singleton(&state, TRAY_SETS, &booking, payload).await?;
    Ok(ok(&request_id.0, entity_view(&set_entity)))
}

async fn list_tray_deliveries(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, false).await?;
    Ok(ok(
        &request_id.0,
        items_view(&booking_entities(&state, TRAY_DELIVERIES, &booking).await?),
    ))
}

async fn create_tray_delivery(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(booking_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let booking = load_booking(&state, &principal, booking_id, true).await?;
    let org_id = org_of(&booking)?;
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(
        &body,
        "direction",
        &["handover", "return_shells"],
        "handover",
    )?;
    let delivery = create_entity(
        &state,
        TRAY_DELIVERIES,
        Some(org_id),
        json!({
            "organizationId": org_id, "bookingId": booking_id,
            "direction": s(&body, "direction").unwrap_or("handover"),
            "shellCount": i(&body, "shellCount"),
            "acceptancePhotos": body.get("acceptancePhotos").cloned().unwrap_or(json!([])),
            "carrierTeam": body.get("carrierTeam").cloned().unwrap_or(json!([])),
            "at": parse_datetime(s(&body, "at")).unwrap_or_else(Utc::now),
            "note": s(&body, "note").unwrap_or_default(),
            "damageDeductionVnd": i(&body, "damageDeductionVnd").max(0),
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&delivery)))
}

// ---------------------------------------------------------------------------
// Internal tasks + handover (#90)
// ---------------------------------------------------------------------------

async fn list_tasks(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut tasks = org_entities(&state, TASKS, org_id).await?;
    if let Some(status) = query_str(&query, "status") {
        tasks.retain(|e| s(&e.payload, "status") == Some(status));
    }
    if let Some(assignee) = query_str(&query, "assigneeStaffId") {
        tasks.retain(|e| s(&e.payload, "assigneeStaffId") == Some(assignee));
    }
    Ok(ok(&request_id.0, items_view(&tasks)))
}

async fn create_task(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_fields(&body, &["title"])?;
    let task = create_entity(
        &state,
        TASKS,
        Some(org_id),
        json!({
            "organizationId": org_id, "title": s(&body, "title").unwrap_or_default(),
            "description": s(&body, "description").unwrap_or_default(),
            "bookingId": body.get("bookingId").cloned().unwrap_or(Value::Null),
            "assigneeStaffId": body.get("assigneeStaffId").cloned().unwrap_or(Value::Null),
            "dueAt": body.get("dueAt").cloned().unwrap_or(Value::Null),
            "priority": s(&body, "priority").unwrap_or("normal"),
            "status": "open", "branchId": body.get("branchId").cloned().unwrap_or(Value::Null),
            "createdBy": principal.user_id,
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&task)))
}

async fn patch_task(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, task_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    require_enum(
        &body,
        "status",
        &["open", "in_progress", "done", "cancelled"],
        "open",
    )?;
    let mut task = get_scoped(&state, TASKS, org_id, task_id).await?;
    merge_patch(
        &mut task.payload,
        &body,
        &[
            "title",
            "description",
            "assigneeStaffId",
            "dueAt",
            "priority",
            "status",
            "branchId",
        ],
    );
    if s(&body, "status") == Some("done") {
        set(&mut task.payload, "completedAt", json!(Utc::now()));
    }
    let task = save_entity(&state, &task).await?;
    Ok(ok(&request_id.0, entity_view(&task)))
}

/// Handover when a staff member leaves: every open task (and invited
/// crew assignment) moves to the successor with an audit trail.
async fn handover_tasks(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let from_id = uuid_of(&body, "fromStaffId").ok_or_else(|| {
        ApiError::validation("fromStaffId", "REQUIRED", "Thiếu nhân sự bàn giao.")
    })?;
    let to_id = uuid_of(&body, "toStaffId").ok_or_else(|| {
        ApiError::validation("toStaffId", "REQUIRED", "Thiếu nhân sự nhận bàn giao.")
    })?;
    get_scoped(&state, STAFF, org_id, from_id).await?;
    get_scoped(&state, STAFF, org_id, to_id).await?;
    let mut moved_tasks = 0;
    for mut task in org_entities(&state, TASKS, org_id).await? {
        if uuid_of(&task.payload, "assigneeStaffId") == Some(from_id)
            && matches!(s(&task.payload, "status"), Some("open" | "in_progress"))
        {
            set(&mut task.payload, "assigneeStaffId", json!(to_id));
            set(
                &mut task.payload,
                "handoverNote",
                json!(s(&body, "note").unwrap_or_default()),
            );
            save_entity(&state, &task).await?;
            moved_tasks += 1;
        }
    }
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "tasks.handover",
        TASKS,
        from_id,
    )
    .await;
    Ok(ok(
        &request_id.0,
        json!({ "movedTasks": moved_tasks, "fromStaffId": from_id, "toStaffId": to_id }),
    ))
}

// ---------------------------------------------------------------------------
// Vendor reports (#91) from real data, branch-scoped
// ---------------------------------------------------------------------------

async fn report(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, kind)): Path<(Uuid, String)>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let branch = query_str(&query, "branchId").map(str::to_owned);
    let in_branch = |payload: &Value| {
        branch
            .as_ref()
            .is_none_or(|want| s(payload, "branchId") == Some(want.as_str()))
    };
    let bookings: Vec<MarketplaceEntity> = org_entities(&state, BOOKINGS, org_id)
        .await?
        .into_iter()
        .filter(|bk| in_branch(&bk.payload))
        .collect();
    let data = match kind.as_str() {
        "revenue" => {
            let mut by_status: HashMap<String, (i64, i64)> = HashMap::new();
            for booking in &bookings {
                let entry = by_status
                    .entry(
                        s(&booking.payload, "status")
                            .unwrap_or("unknown")
                            .to_owned(),
                    )
                    .or_default();
                entry.0 += 1;
                entry.1 += i(&booking.payload, "totalVnd");
            }
            let receivables = org_entities(&state, RECEIVABLES, org_id).await?;
            let paid: i64 = receivables
                .iter()
                .filter(|r| s(&r.payload, "status") == Some("paid"))
                .map(|r| i(&r.payload, "amountVnd"))
                .sum();
            json!({
                "kind": "revenue", "branchId": branch,
                "byStatus": by_status.iter().map(|(status, (count, total))| json!({ "status": status, "count": count, "totalVnd": total })).collect::<Vec<_>>(),
                "collectedVnd": paid,
                "bookingCount": bookings.len(),
            })
        }
        "receivables" => {
            let now = Utc::now();
            let receivables = org_entities(&state, RECEIVABLES, org_id).await?;
            let open: Vec<Value> = receivables.iter()
                .filter(|r| matches!(s(&r.payload, "status"), Some("pending" | "overdue" | "partially_paid")))
                .map(|r| {
                    let due = parse_datetime(s(&r.payload, "dueAt"));
                    json!({
                        "id": r.id, "bookingId": r.payload.get("bookingId").cloned().unwrap_or(Value::Null),
                        "kind": s(&r.payload, "kind").unwrap_or_default(),
                        "amountVnd": i(&r.payload, "amountVnd"), "paidVnd": i(&r.payload, "paidVnd"),
                        "dueAt": r.payload.get("dueAt").cloned().unwrap_or(Value::Null),
                        "overdue": due.is_some_and(|d| d < now),
                    })
                }).collect();
            let overdue_total: i64 = open
                .iter()
                .filter(|r| b(r, "overdue"))
                .map(|r| i(r, "amountVnd") - i(r, "paidVnd"))
                .sum();
            json!({ "kind": "receivables", "branchId": branch, "open": open, "overdueTotalVnd": overdue_total })
        }
        "resources" => {
            let reservations = org_entities(&state, RESERVATIONS, org_id).await?;
            let mut by_resource: HashMap<String, (i64, i64)> = HashMap::new();
            for reservation in reservations
                .iter()
                .filter(|r| s(&r.payload, "status") == Some("active"))
            {
                let key = s(&reservation.payload, "resourceId")
                    .unwrap_or_default()
                    .to_owned();
                let minutes = match (
                    parse_datetime(s(&reservation.payload, "startsAt")),
                    parse_datetime(s(&reservation.payload, "endsAt")),
                ) {
                    (Some(a), Some(b)) => (b - a).num_minutes().max(0),
                    _ => 0,
                };
                let entry = by_resource.entry(key).or_default();
                entry.0 += 1;
                entry.1 += minutes;
            }
            json!({
                "kind": "resources", "branchId": branch,
                "items": by_resource.iter().map(|(resource_id, (count, minutes))| json!({ "resourceId": resource_id, "activeReservations": count, "reservedMinutes": minutes })).collect::<Vec<_>>(),
            })
        }
        "sales" => {
            let mut leads: Vec<Value> = Vec::new();
            for lead in org_entities(&state, VENDOR_LEADS, org_id).await? {
                leads.push(crm_view(&state, &lead).await);
            }
            for lead in org_entities(&state, CRM_LEADS, org_id).await? {
                leads.push(entity_view(&lead));
            }
            let total = leads.len();
            let won = leads
                .iter()
                .filter(|l| s(l, "status") == Some("won"))
                .count();
            let quoted = leads
                .iter()
                .filter(|l| matches!(s(l, "status"), Some("quoted" | "won")))
                .count();
            let mut by_assignee: HashMap<String, (i64, i64)> = HashMap::new();
            for lead in &leads {
                let key = s(lead, "assigneeStaffId")
                    .unwrap_or("unassigned")
                    .to_owned();
                let entry = by_assignee.entry(key).or_default();
                entry.0 += 1;
                if s(lead, "status") == Some("won") {
                    entry.1 += 1;
                }
            }
            json!({
                "kind": "sales", "branchId": branch, "totalLeads": total, "quoted": quoted, "won": won,
                "conversionPercent": if total > 0 { money_to_float(i64::try_from(won).unwrap_or(0)) * 100.0 / money_to_float(i64::try_from(total).unwrap_or(1)) } else { 0.0 },
                "byAssignee": by_assignee.iter().map(|(assignee, (count, won_count))| json!({ "assigneeStaffId": assignee, "leads": count, "won": won_count })).collect::<Vec<_>>(),
            })
        }
        "staff" => {
            let assignments = org_entities(&state, CREW, org_id).await?;
            let staff_list = org_entities(&state, STAFF, org_id).await?;
            let items: Vec<Value> = staff_list.iter().filter(|st| in_branch(&st.payload)).map(|st| {
                let mine: Vec<&MarketplaceEntity> = assignments.iter()
                    .filter(|a| uuid_of(&a.payload, "staffId") == Some(st.id)).collect();
                let completed = mine.iter().filter(|a| s(&a.payload, "status") == Some("completed")).count();
                let minutes: i64 = mine.iter()
                    .filter(|a| matches!(s(&a.payload, "status"), Some("confirmed" | "completed")))
                    .map(|a| match (parse_datetime(s(&a.payload, "startsAt")), parse_datetime(s(&a.payload, "endsAt"))) {
                        (Some(x), Some(y)) => (y - x).num_minutes().max(0),
                        _ => 0,
                    }).sum();
                json!({
                    "staffId": st.id, "staffName": s(&st.payload, "displayName").unwrap_or_default(),
                    "assignments": mine.len(), "completed": completed, "bookedMinutes": minutes,
                })
            }).collect();
            json!({ "kind": "staff", "branchId": branch, "items": items })
        }
        "inventory" => {
            let garments = org_entities(&state, GARMENTS, org_id).await?;
            let equipment = org_entities(&state, EQUIPMENT, org_id).await?;
            let handovers = org_entities(&state, HANDOVERS, org_id).await?;
            let count_by = |units: &[MarketplaceEntity]| {
                let mut map: HashMap<String, i64> = HashMap::new();
                for unit in units.iter().filter(|u| in_branch(&u.payload)) {
                    *map.entry(s(&unit.payload, "status").unwrap_or("unknown").to_owned())
                        .or_default() += 1;
                }
                map
            };
            json!({
                "kind": "inventory", "branchId": branch,
                "garmentsByStatus": count_by(&garments),
                "equipmentByStatus": count_by(&equipment),
                "garmentRentals": handovers.len(),
            })
        }
        _ => return Err(ApiError::not_found()),
    };
    if query_str(&query, "format") == Some("csv") {
        let mut csv = String::from("key,value\n");
        if let Some(object) = data.as_object() {
            for (key, value) in object {
                if value.is_number() || value.is_string() {
                    let _ = writeln!(csv, "{key},{}", value.to_string().trim_matches('"'));
                }
            }
        }
        return Ok((
            StatusCode::OK,
            [("content-type", "text/csv; charset=utf-8")],
            csv,
        )
            .into_response());
    }
    Ok(ok(&request_id.0, data))
}

// ---------------------------------------------------------------------------
// Vendor templates (#92), branch transfers (#93), imports (#94)
// ---------------------------------------------------------------------------

async fn list_templates(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let mut templates = org_entities(&state, TEMPLATES, org_id).await?;
    if let Some(kind) = query_str(&query, "kind") {
        templates.retain(|e| s(&e.payload, "kind") == Some(kind));
    }
    Ok(ok(&request_id.0, items_view(&templates)))
}

async fn create_template(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["name", "body"])?;
    require_enum(
        &body,
        "kind",
        &["quote", "contract", "run_sheet", "checklist"],
        "quote",
    )?;
    let name = s(&body, "name").unwrap_or_default().trim().to_owned();
    let kind = s(&body, "kind").unwrap_or("quote").to_owned();
    let version = org_entities(&state, TEMPLATES, org_id)
        .await?
        .iter()
        .filter(|t| {
            s(&t.payload, "name") == Some(name.as_str())
                && s(&t.payload, "kind") == Some(kind.as_str())
        })
        .map(|t| i(&t.payload, "version"))
        .max()
        .unwrap_or(0)
        + 1;
    let template = create_entity(
        &state,
        TEMPLATES,
        Some(org_id),
        json!({
            "organizationId": org_id, "name": name, "kind": kind, "version": version,
            "body": s(&body, "body").unwrap_or_default(),
            "variables": body.get("variables").cloned().unwrap_or(json!([])),
            "optionalClauses": body.get("optionalClauses").cloned().unwrap_or(json!([])),
            "active": true,
        }),
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&template)))
}

async fn render_template(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, template_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    let template = get_scoped(&state, TEMPLATES, org_id, template_id).await?;
    let mut rendered = s(&template.payload, "body").unwrap_or_default().to_owned();
    if let Some(variables) = body.get("variables").and_then(Value::as_object) {
        for (key, value) in variables {
            let text = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            rendered = rendered.replace(&format!("{{{{{key}}}}}"), &text);
        }
    }
    Ok(ok(
        &request_id.0,
        json!({
            "templateId": template.id, "version": i(&template.payload, "version"),
            "rendered": rendered,
        }),
    ))
}

async fn list_transfers(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MEMBERS)?;
    Ok(ok(
        &request_id.0,
        items_view(&org_entities(&state, TRANSFERS, org_id).await?),
    ))
}

async fn create_transfer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_enum(
        &body,
        "resourceKind",
        &["garment", "equipment", "staff"],
        "garment",
    )?;
    require_fields(&body, &["resourceId", "toBranchId"])?;
    let transfer = create_entity(
        &state,
        TRANSFERS,
        Some(org_id),
        json!({
            "organizationId": org_id,
            "resourceKind": s(&body, "resourceKind").unwrap_or("garment"),
            "resourceId": body.get("resourceId").cloned().unwrap_or(Value::Null),
            "fromBranchId": body.get("fromBranchId").cloned().unwrap_or(Value::Null),
            "toBranchId": body.get("toBranchId").cloned().unwrap_or(Value::Null),
            "scheduledAt": body.get("scheduledAt").cloned().unwrap_or(Value::Null),
            "responsibleStaffId": body.get("responsibleStaffId").cloned().unwrap_or(Value::Null),
            "status": "scheduled", "note": s(&body, "note").unwrap_or_default(),
        }),
    )
    .await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "transfer.created",
        TRANSFERS,
        transfer.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&transfer)))
}

async fn complete_transfer(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, transfer_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut transfer = get_scoped(&state, TRANSFERS, org_id, transfer_id).await?;
    if s(&transfer.payload, "status") == Some("completed") {
        return Err(ApiError::conflict(
            "TRANSFER_STATE",
            "Phiếu điều chuyển đã hoàn thành.",
        ));
    }
    let kind = match s(&transfer.payload, "resourceKind") {
        Some("equipment") => EQUIPMENT,
        Some("staff") => STAFF,
        _ => GARMENTS,
    };
    if let Some(resource_id) = uuid_of(&transfer.payload, "resourceId") {
        if let Ok(mut unit) = get_scoped(&state, kind, org_id, resource_id).await {
            set(
                &mut unit.payload,
                "branchId",
                transfer
                    .payload
                    .get("toBranchId")
                    .cloned()
                    .unwrap_or(Value::Null),
            );
            save_entity(&state, &unit).await?;
        }
    }
    set(&mut transfer.payload, "status", json!("completed"));
    set(&mut transfer.payload, "completedAt", json!(Utc::now()));
    let transfer = save_entity(&state, &transfer).await?;
    Ok(ok(&request_id.0, entity_view(&transfer)))
}

/// Import preview/confirm (#94): rows arrive as parsed spreadsheet
/// rows (the web client parses .xlsx/.csv) or raw CSV text. Preview
/// validates and reports duplicates; confirm creates only valid,
/// non-duplicate rows — never a silent overwrite.
fn import_rows(body: &Value) -> Vec<Value> {
    if let Some(rows) = body.get("rows").and_then(Value::as_array) {
        return rows.clone();
    }
    let Some(csv) = s(body, "csv") else {
        return Vec::new();
    };
    let mut lines = csv.lines();
    let Some(header) = lines.next() else {
        return Vec::new();
    };
    let columns: Vec<String> = header.split(',').map(|c| c.trim().to_owned()).collect();
    lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            let mut row = json!({});
            for (index, column) in columns.iter().enumerate() {
                set(
                    &mut row,
                    column,
                    json!(cells.get(index).map_or("", |c| c.trim())),
                );
            }
            row
        })
        .collect()
}

async fn import_validate(
    state: &AppState,
    org_id: Uuid,
    kind: &str,
    rows: &[Value],
) -> ApiResult<Value> {
    let mut valid = Vec::new();
    let mut errors = Vec::new();
    let existing_serials: Vec<String> = match kind {
        "garments" => org_entities(state, GARMENTS, org_id)
            .await?
            .iter()
            .filter_map(|u| s(&u.payload, "serial").map(str::to_owned))
            .collect(),
        "equipment" => org_entities(state, EQUIPMENT, org_id)
            .await?
            .iter()
            .filter_map(|u| s(&u.payload, "serial").map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    };
    for (index, row) in rows.iter().enumerate() {
        let problem = match kind {
            "customers" if s(row, "customerName").unwrap_or_default().trim().is_empty() => {
                Some("Thiếu customerName")
            }
            "staff" if s(row, "displayName").unwrap_or_default().trim().is_empty() => {
                Some("Thiếu displayName")
            }
            "garments" | "equipment" if s(row, "serial").unwrap_or_default().trim().is_empty() => {
                Some("Thiếu serial")
            }
            "garments" | "equipment"
                if existing_serials
                    .iter()
                    .any(|serial| serial == s(row, "serial").unwrap_or_default().trim()) =>
            {
                Some("Serial đã tồn tại, không ghi đè")
            }
            "services" if s(row, "name").unwrap_or_default().trim().is_empty() => {
                Some("Thiếu name")
            }
            _ => None,
        };
        match problem {
            Some(message) => errors.push(json!({ "row": index + 1, "error": message })),
            None => valid.push(row.clone()),
        }
    }
    Ok(
        json!({ "kind": kind, "totalRows": rows.len(), "validRows": valid.len(), "errors": errors, "valid": valid }),
    )
}

async fn import_preview(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_enum(
        &body,
        "kind",
        &["customers", "staff", "garments", "equipment", "services"],
        "customers",
    )?;
    let kind = s(&body, "kind").unwrap_or("customers").to_owned();
    let rows = import_rows(&body);
    let preview = import_validate(&state, org_id, &kind, &rows).await?;
    Ok(ok(&request_id.0, preview))
}

async fn import_confirm(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_enum(
        &body,
        "kind",
        &["customers", "staff", "garments", "equipment", "services"],
        "customers",
    )?;
    let kind = s(&body, "kind").unwrap_or("customers").to_owned();
    let rows = import_rows(&body);
    let preview = import_validate(&state, org_id, &kind, &rows).await?;
    let valid = arr(&preview, "valid").to_vec();
    let mut created_ids = Vec::new();
    for row in &valid {
        let entity = match kind.as_str() {
            "customers" => create_entity(&state, CRM_LEADS, Some(org_id), json!({
                "organizationId": org_id, "source": "import", "status": "new", "sourceLocked": true,
                "customerName": s(row, "customerName").unwrap_or_default(),
                "phone": s(row, "phone").unwrap_or_default(),
                "weddingDate": row.get("weddingDate").cloned().unwrap_or(Value::Null),
                "needs": s(row, "needs").unwrap_or_default(),
            })).await?,
            "staff" => create_entity(&state, STAFF, Some(org_id), json!({
                "organizationId": org_id, "displayName": s(row, "displayName").unwrap_or_default(),
                "employmentType": s(row, "employmentType").unwrap_or("employee"),
                "roles": [], "skills": [], "serviceAreas": [],
                "maxShiftsPerDay": 2, "minRestHours": 8, "status": "active",
                "phone": s(row, "phone").unwrap_or_default(),
            })).await?,
            "garments" => create_entity(&state, GARMENTS, Some(org_id), json!({
                "organizationId": org_id, "serial": s(row, "serial").unwrap_or_default(),
                "name": s(row, "name").unwrap_or_default(), "kind": s(row, "kind").unwrap_or("dress"),
                "size": s(row, "size").unwrap_or_default(), "color": s(row, "color").unwrap_or_default(),
                "status": "available", "condition": "good", "history": [],
            })).await?,
            "equipment" => create_entity(&state, EQUIPMENT, Some(org_id), json!({
                "organizationId": org_id, "serial": s(row, "serial").unwrap_or_default(),
                "name": s(row, "name").unwrap_or_default(), "kind": s(row, "kind").unwrap_or("equipment"),
                "status": "available", "condition": "good", "history": [],
            })).await?,
            _ => create_entity(&state, TEMPLATES, Some(org_id), json!({
                "organizationId": org_id, "name": s(row, "name").unwrap_or_default(),
                "kind": "quote", "version": 1, "body": s(row, "description").unwrap_or_default(),
                "variables": [], "optionalClauses": [], "active": true, "importedService": true,
            })).await?,
        };
        created_ids.push(json!(entity.id));
    }
    let record = create_entity(
        &state,
        IMPORTS,
        Some(org_id),
        json!({
            "organizationId": org_id, "kind": kind, "totalRows": rows.len(),
            "createdCount": created_ids.len(),
            "errors": preview.get("errors").cloned().unwrap_or(json!([])),
            "importedBy": principal.user_id,
        }),
    )
    .await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "import.confirmed",
        IMPORTS,
        record.id,
    )
    .await;
    Ok(created(
        &request_id.0,
        json!({
            "importId": record.id, "kind": kind, "createdCount": created_ids.len(),
            "createdIds": created_ids,
            "errors": preview.get("errors").cloned().unwrap_or(json!([])),
        }),
    ))
}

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
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn register(app: &Router, email: &str) -> (String, String) {
        let suffix: u32 = email.bytes().fold(0_u32, |acc, byte| {
            acc.wrapping_mul(31).wrapping_add(u32::from(byte))
        }) % 10_000_000;
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/auth/register",
            None,
            Some(json!({
                "email": email, "phone": format!("091{suffix:07}"),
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
            body["data"]["user"]["id"]
                .as_str()
                .expect("user id")
                .to_owned(),
        )
    }

    struct Setup {
        app: Router,
        store: SharedStore,
        owner: String,
        org_id: String,
        couple: String,
        booking_id: String,
    }

    async fn setup(prefix: &str) -> Setup {
        let (app, store) = test_app();
        let (owner, _) = register(&app, &format!("owner-{prefix}@example.com")).await;
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/organizations",
            Some(&owner),
            Some(json!({ "name": format!("Vendor {prefix}"), "kind": "studio" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "org: {body}");
        let org_id = body["data"]["organization"]["id"]
            .as_str()
            .expect("org id")
            .to_owned();
        let (couple, couple_id) = register(&app, &format!("couple-{prefix}@example.com")).await;
        let booking_id = Uuid::new_v4();
        let starts = Utc::now() + Duration::days(30);
        store
            .put_marketplace_entity(MarketplaceEntity {
                kind: BOOKINGS.to_owned(),
                id: booking_id,
                scope_id: Some(Uuid::parse_str(&org_id).expect("org uuid")),
                payload: json!({
                    "organizationId": org_id, "coupleUserId": couple_id,
                    "weddingProjectId": Uuid::new_v4(), "status": "confirmed",
                    "startsAt": starts, "endsAt": starts + Duration::hours(4),
                    "location": "Hà Nội", "totalVnd": 20_000_000, "extras": [],
                }),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            })
            .await
            .expect("booking seeded");
        Setup {
            app,
            store,
            owner,
            org_id,
            couple,
            booking_id: booking_id.to_string(),
        }
    }

    fn at(days: i64, hour: u32) -> DateTime<Utc> {
        let date = (Utc::now() + Duration::days(days)).date_naive();
        DateTime::from_naive_utc_and_offset(date.and_hms_opt(hour, 0, 0).expect("time"), Utc)
    }

    #[tokio::test]
    async fn crm_pipeline_isolation_and_convert() {
        let setup = setup("crm").await;
        let org = &setup.org_id;
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/crm-leads"),
            Some(&setup.owner),
            Some(json!({
                "customerName": "An Bình", "phone": "0901111111",
                "weddingDate": "2027-01-10", "budgetMaxVnd": 50_000_000, "source": "facebook",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let lead_id = body["data"]["id"].as_str().expect("lead").to_owned();
        // Duplicate phone + wedding date is blocked (source guard).
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/crm-leads"),
            Some(&setup.owner),
            Some(json!({
                "customerName": "An Bình", "phone": "0901111111", "weddingDate": "2027-01-10",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        // Lost needs a reason.
        let (status, _) = call(
            &setup.app,
            "PATCH",
            &format!("/api/v1/organizations/{org}/crm-leads/{lead_id}"),
            Some(&setup.owner),
            Some(json!({ "status": "lost" })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        // Convert to quote.
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/crm-leads/{lead_id}/convert-to-quote"),
            Some(&setup.owner),
            Some(json!({
                "lineItems": [{ "label": "Gói chụp", "quantity": 1, "unitPriceVnd": 15_000_000 }],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["totalVnd"], 15_000_000);
        // Another organization's owner cannot see this pipeline.
        let (outsider, _) = register(&setup.app, "outsider-crm@example.com").await;
        let (status, _) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/crm-leads"),
            Some(&outsider),
            None,
        )
        .await;
        assert!(
            status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
            "{status}"
        );
        // Couple cannot read vendor ops of the booking's org.
        let (status, _) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/staff-profiles"),
            Some(&setup.couple),
            None,
        )
        .await;
        assert!(
            status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
            "{status}"
        );
    }

    #[tokio::test]
    async fn crew_shift_leave_attendance_rules() {
        let setup = setup("crew").await;
        let org = &setup.org_id;
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/staff-profiles"),
            Some(&setup.owner),
            Some(json!({
                "displayName": "Thợ Chụp A", "roles": ["photographer"],
                "maxShiftsPerDay": 1, "minRestHours": 8,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let staff_id = body["data"]["id"].as_str().expect("staff").to_owned();
        assert!(
            body["data"]["resourceId"].is_string(),
            "resource synced: {body}"
        );
        // Crew invite + overlap blocked.
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/crew-assignments", setup.booking_id),
            Some(&setup.owner),
            Some(json!({ "staffId": staff_id, "role": "photographer" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let assignment_id = body["data"]["id"].as_str().expect("assignment").to_owned();
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/crew-assignments", setup.booking_id),
            Some(&setup.owner),
            Some(json!({ "staffId": staff_id, "role": "photographer" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "overlap blocked");
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/crew-assignments/{assignment_id}/respond"),
            Some(&setup.owner),
            Some(json!({ "response": "confirmed" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        // Shift limit + rest.
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/shifts"),
            Some(&setup.owner),
            Some(json!({
                "staffId": staff_id, "startsAt": at(5, 8), "endsAt": at(5, 12),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let shift_id = body["data"]["id"].as_str().expect("shift").to_owned();
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/shifts"),
            Some(&setup.owner),
            Some(json!({
                "staffId": staff_id, "startsAt": at(5, 14), "endsAt": at(5, 18),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "day limit");
        // Attendance OT beyond planned shift end.
        let (status, body) = call(
            &setup.app,
            "POST",
            "/api/v1/attendances/check-in",
            Some(&setup.owner),
            Some(json!({
                "organizationId": org, "staffId": staff_id, "shiftId": shift_id, "at": at(5, 8),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let attendance_id = body["data"]["id"].as_str().expect("attendance").to_owned();
        let (status, body) = call(
            &setup.app,
            "POST",
            "/api/v1/attendances/check-out",
            Some(&setup.owner),
            Some(json!({ "attendanceId": attendance_id, "at": at(5, 13) })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["overtimeMinutes"], 60);
        assert_eq!(body["data"]["workedMinutes"], 300);
    }

    #[tokio::test]
    async fn garment_cleaning_blocks_and_deposit_inspection() {
        let setup = setup("dress").await;
        let org = &setup.org_id;
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/garment-units"),
            Some(&setup.owner),
            Some(json!({
                "serial": "VAY-001", "name": "Váy ren", "size": "M", "color": "trắng",
                "rentalPriceVnd": 3_000_000, "assetDepositVnd": 2_000_000, "status": "cleaning",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let unit_id = body["data"]["id"].as_str().expect("unit").to_owned();
        // Cleaning blocks rental.
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/garment-handovers", setup.booking_id),
            Some(&setup.owner),
            Some(json!({
                "garmentUnitId": unit_id, "startsAt": at(10, 8), "endsAt": at(12, 8),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "cleaning blocks");
        let (status, _) = call(
            &setup.app,
            "PATCH",
            &format!("/api/v1/organizations/{org}/garment-units/{unit_id}"),
            Some(&setup.owner),
            Some(json!({ "status": "available" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/garment-handovers", setup.booking_id),
            Some(&setup.owner),
            Some(json!({
                "garmentUnitId": unit_id, "startsAt": at(10, 8), "endsAt": at(12, 8),
                "checkoutPhotos": ["https://example.com/a.jpg"],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let handover_id = body["data"]["id"].as_str().expect("handover").to_owned();
        // Deduction without evidence and above deposit both rejected.
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/garment-handovers/{handover_id}/inspect"),
            Some(&setup.owner),
            Some(json!({ "outcome": "cleaning", "damageDeductionVnd": 500_000 })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/garment-handovers/{handover_id}/inspect"),
            Some(&setup.owner),
            Some(json!({
                "outcome": "cleaning", "damageDeductionVnd": 3_000_000,
                "evidencePhotos": ["https://example.com/b.jpg"],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/garment-handovers/{handover_id}/inspect"),
            Some(&setup.owner),
            Some(json!({
                "outcome": "cleaning", "damageDeductionVnd": 500_000,
                "evidencePhotos": ["https://example.com/b.jpg"], "note": "Rách ren",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["depositRefundVnd"], 1_500_000);
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/garment-units?status=cleaning"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 1);
    }

    #[tokio::test]
    async fn gallery_selection_limits_and_studio_gates() {
        let setup = setup("studio").await;
        // Backup gate.
        let (status, _) = call(&setup.app, "PUT", &format!("/api/v1/bookings/{}/photo-session", setup.booking_id),
            Some(&setup.owner), Some(json!({
                "status": "proofing",
                "ingestChecklist": [{ "label": "Ingest thẻ", "done": true }, { "label": "Checksum", "done": false }],
            }))).await;
        assert_eq!(status, StatusCode::CONFLICT, "backup gate");
        let (status, _) = call(&setup.app, "PUT", &format!("/api/v1/bookings/{}/photo-session", setup.booking_id),
            Some(&setup.owner), Some(json!({
                "status": "proofing", "shotList": ["Lễ gia tiên"],
                "ingestChecklist": [{ "label": "Ingest thẻ", "done": true }, { "label": "Checksum", "done": true }],
            }))).await;
        assert_eq!(status, StatusCode::OK);
        // Gallery with included 2, extra 100k, hard cap 4.
        let photos: Vec<Value> = (1..=5)
            .map(
                |n| json!({ "id": format!("p{n}"), "url": format!("https://example.com/{n}.jpg") }),
            )
            .collect();
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!(
                "/api/v1/bookings/{}/photo-gallery/publish",
                setup.booking_id
            ),
            Some(&setup.owner),
            Some(json!({
                "photos": photos, "includedSelectionCount": 2,
                "extraPhotoPriceVnd": 100_000, "maxSelectionCount": 4,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let token = body["data"]["galleryToken"]
            .as_str()
            .expect("token")
            .to_owned();
        assert!(
            body["data"].get("tokenHash").is_none(),
            "hash never exposed"
        );
        let (status, _) = call(
            &setup.app,
            "PUT",
            &format!("/api/v1/public/galleries/{token}/selection"),
            None,
            Some(json!({ "selectedPhotoIds": ["p1", "p2", "p3", "p4", "p5"] })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "hard cap");
        let (status, body) = call(&setup.app, "PUT", &format!("/api/v1/public/galleries/{token}/selection"),
            None, Some(json!({ "selectedPhotoIds": ["p1", "p2", "p3"], "comments": { "p3": "Làm sáng da" } }))).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["extraCount"], 1);
        assert_eq!(body["data"]["extraChargeVnd"], 100_000);
        // Retouch round increments on changes requested.
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/retouch-jobs", setup.booking_id),
            Some(&setup.owner),
            Some(json!({ "photoIds": ["p1", "p2", "p3"] })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let job_id = body["data"]["id"].as_str().expect("job").to_owned();
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/retouch-jobs/{job_id}/review"),
            Some(&setup.couple),
            Some(json!({ "decision": "changes_requested", "note": "Chỉnh lại p2" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["round"], 2);
    }

    #[tokio::test]
    async fn banquet_beo_makeup_car_tray() {
        let setup = setup("venue").await;
        let org = &setup.org_id;
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/halls"),
            Some(&setup.owner),
            Some(json!({ "name": "Sảnh A", "capacityTables": 40, "capacityGuests": 400 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let hall_id = body["data"]["id"].as_str().expect("hall").to_owned();
        // Guaranteed below minimum rejected; reserve above hall rejected.
        let (status, _) = call(
            &setup.app,
            "PATCH",
            &format!("/api/v1/bookings/{}/banquet-detail", setup.booking_id),
            Some(&setup.owner),
            Some(json!({ "hallId": hall_id, "tablesMinimum": 20, "tablesGuaranteed": 15 })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let (status, body) = call(
            &setup.app,
            "PATCH",
            &format!("/api/v1/bookings/{}/banquet-detail", setup.booking_id),
            Some(&setup.owner),
            Some(json!({
                "hallId": hall_id, "tablesMinimum": 20, "tablesExpected": 25,
                "tablesGuaranteed": 28, "tablesReserve": 32,
                "menu": [{ "name": "Gà hấp", "course": "chính" }],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        // BEO carries table counts + menu.
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/bookings/{}/beo", setup.booking_id),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["tables"]["guaranteed"], 28);
        assert_eq!(body["data"]["tables"]["reserve"], 32);
        // Makeup overlap for same artist.
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/staff-profiles"),
            Some(&setup.owner),
            Some(json!({ "displayName": "Makeup B", "roles": ["makeup"] })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let artist_id = body["data"]["id"].as_str().expect("artist").to_owned();
        let subject = json!({
            "subjectName": "Cô dâu", "artistStaffId": artist_id,
            "startsAt": at(30, 5), "endsAt": at(30, 7), "allergies": "Không",
        });
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/makeup-subjects", setup.booking_id),
            Some(&setup.owner),
            Some(subject.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/makeup-subjects", setup.booking_id),
            Some(&setup.owner),
            Some(subject),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "artist overlap");
        // Car overtime: 10 extra km * 15k + 1.5 extra h * 200k = 450k.
        let (status, body) = call(
            &setup.app,
            "PATCH",
            &format!("/api/v1/bookings/{}/transport-detail", setup.booking_id),
            Some(&setup.owner),
            Some(json!({
                "plate": "30A-123.45", "route": ["Nhà gái", "Nhà trai"],
                "includedKm": 50, "actualKm": 60, "extraKmRateVnd": 15_000,
                "includedHours": 4, "actualHours": 5.5, "extraHourRateVnd": 200_000,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["overtimeVnd"], 450_000);
        // Tray set + shell return.
        let (status, _) = call(
            &setup.app,
            "PUT",
            &format!("/api/v1/bookings/{}/tray-set", setup.booking_id),
            Some(&setup.owner),
            Some(json!({
                "region": "bac", "items": [{ "name": "Tráp cau", "quantity": 1 }],
                "carrierTeam": ["Nam 1", "Nam 2"], "shellCount": 5,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/tray-deliveries", setup.booking_id),
            Some(&setup.owner),
            Some(json!({
                "direction": "return_shells", "shellCount": 5,
                "acceptancePhotos": ["https://example.com/tray.jpg"],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }

    #[tokio::test]
    async fn payroll_commission_reversal_reports_templates_import() {
        let setup = setup("payroll").await;
        let org = &setup.org_id;
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/staff-profiles"),
            Some(&setup.owner),
            Some(json!({ "displayName": "Sale C", "roles": ["sale"] })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let staff_id = body["data"]["id"].as_str().expect("staff").to_owned();
        // Rules: 500k per job + 2% of booking total (vendor config).
        for rule in [
            json!({ "kind": "per_job_fixed", "role": "sale", "fixedAmountVnd": 500_000 }),
            json!({ "kind": "percent_of_booking", "role": "sale", "percent": 2 }),
        ] {
            let (status, body) = call(
                &setup.app,
                "POST",
                &format!("/api/v1/organizations/{org}/compensation-rules"),
                Some(&setup.owner),
                Some(rule),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{body}");
        }
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/bookings/{}/crew-assignments", setup.booking_id),
            Some(&setup.owner),
            Some(json!({ "staffId": staff_id, "role": "sale" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let assignment_id = body["data"]["id"].as_str().expect("assignment").to_owned();
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/crew-assignments/{assignment_id}/status"),
            Some(&setup.owner),
            Some(json!({ "status": "completed" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/payroll-periods"),
            Some(&setup.owner),
            Some(json!({
                "label": "Kỳ thử", "startsAt": at(0, 0), "endsAt": at(60, 0),
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let period_id = body["data"]["id"].as_str().expect("period").to_owned();
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/payroll-periods/{period_id}/lock"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        // 500k + 2% of 20,000,000 = 900,000.
        assert_eq!(body["data"]["payslips"][0]["totalVnd"], 900_000, "{body}");
        // Reports from real data.
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/reports/revenue"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["bookingCount"], 1);
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/reports/staff"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["items"][0]["completed"], 1);
        // Templates version + render.
        for _ in 0..2 {
            let (status, _) = call(
                &setup.app,
                "POST",
                &format!("/api/v1/organizations/{org}/templates"),
                Some(&setup.owner),
                Some(json!({
                    "name": "Báo giá chuẩn", "kind": "quote",
                    "body": "Xin chào {{customerName}}, tổng {{total}}",
                })),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED);
        }
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/templates?kind=quote"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let items = body["data"]["items"].as_array().expect("templates");
        assert_eq!(items.len(), 2);
        assert_eq!(items[1]["version"], 2);
        let template_id = items[1]["id"].as_str().expect("template").to_owned();
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/templates/{template_id}/render"),
            Some(&setup.owner),
            Some(json!({ "variables": { "customerName": "An", "total": "15tr" } })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["rendered"], "Xin chào An, tổng 15tr");
        // Import preview reports duplicates; confirm creates valid only.
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/garment-units"),
            Some(&setup.owner),
            Some(json!({ "serial": "VAY-100", "name": "Váy A" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let rows = json!({ "kind": "garments", "rows": [
            { "serial": "VAY-100", "name": "Trùng" },
            { "serial": "VAY-101", "name": "Váy B" },
            { "name": "Thiếu serial" },
        ]});
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/imports/preview"),
            Some(&setup.owner),
            Some(rows.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["validRows"], 1);
        assert_eq!(body["data"]["errors"].as_array().expect("errors").len(), 2);
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/imports/confirm"),
            Some(&setup.owner),
            Some(rows),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["createdCount"], 1);
        // Branch transfer moves the garment.
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/garment-units"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let unit_id = body["data"]["items"][0]["id"]
            .as_str()
            .expect("unit")
            .to_owned();
        let branch_id = Uuid::new_v4().to_string();
        let (status, body) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/resource-transfers"),
            Some(&setup.owner),
            Some(json!({
                "resourceKind": "garment", "resourceId": unit_id, "toBranchId": branch_id,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let transfer_id = body["data"]["id"].as_str().expect("transfer").to_owned();
        let (status, _) = call(
            &setup.app,
            "POST",
            &format!("/api/v1/organizations/{org}/resource-transfers/{transfer_id}/complete"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = call(
            &setup.app,
            "GET",
            &format!("/api/v1/organizations/{org}/garment-units?branchId={branch_id}"),
            Some(&setup.owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 1);
        let _ = &setup.store;
    }
}
