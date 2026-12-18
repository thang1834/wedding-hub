//! Couple planning (GĐ1, features #15-#34): multi-event wedding project,
//! family collaboration with per-section permissions, checklist, two-family
//! budget, guests by household, wedding website + per-household invitation
//! links with RSVP, seating scenarios, private gift book, run-of-show,
//! paperwork/documents, moodboard, reminders, QR check-in, guest album,
//! lunar countdown, exports and vendor tracking.
//!
//! Isolation: every aggregate row carries `wedding_project_id`; handlers
//! resolve the caller's project membership and section permission before
//! touching data, so a member of one project can never read another
//! project's rows. Budget and the gift book are hidden from family
//! members by default (feature #16/#24). Invitation tokens are stored
//! only as SHA-256 hashes and can be revoked (feature #22); gift QR money
//! goes straight to the couple's account — the platform never holds it.

use crate::audit;
use crate::auth::{hash_token, AuthUser};
use crate::error::{created, ok, ApiError, ApiResult};
use crate::lunar;
use crate::models::PlanningEntity;
use crate::notifications;
use crate::planning_io;
use crate::routes::RequestId;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{delete, get, patch, post, put};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

const PROJECTS: &str = "wedding_projects";
const EVENTS: &str = "wedding_events";
const MEMBERS: &str = "project_members";
const CHECKLIST: &str = "checklist_items";
const BUDGET: &str = "budget_items";
const HOUSEHOLDS: &str = "guest_households";
const LINKS: &str = "invitation_links";
const WEBSITES: &str = "wedding_websites";
const WISHES: &str = "wishes";
const PHOTOS: &str = "guest_photos";
const TABLE_PLANS: &str = "table_plans";
const GIFTS: &str = "gift_records";
const RUN_OF_SHOW: &str = "run_of_show_items";
const DOCUMENTS: &str = "couple_documents";
const MOODBOARD: &str = "moodboard_items";
const VENDORS: &str = "vendor_trackings";
const CHECKINS: &str = "guest_checkins";
const REMINDER_LOGS: &str = "reminder_logs";

const EVENT_KINDS: &[&str] = &[
    "dam_ngo",
    "an_hoi",
    "gia_tien",
    "ruoc_dau",
    "tiec_nha_gai",
    "tiec_nha_trai",
    "bao_hy",
    "lai_mat",
    "other",
];

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/calendar/lunar", get(lunar_calendar))
        .route(
            "/api/v1/wedding-projects",
            post(create_project).get(list_projects),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}",
            get(get_project).patch(patch_project),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/overview",
            get(overview),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/members",
            get(list_members),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/members/invite",
            post(invite_member),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/members/{member_id}",
            patch(patch_member).delete(delete_member),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/events",
            get(list_events).post(create_event),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/events/{event_id}",
            patch(patch_event).delete(delete_event),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/checklist",
            get(list_checklist),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/checklist/apply-template",
            post(apply_checklist_template),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/checklist/items",
            post(create_checklist_item),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/checklist/items/{item_id}",
            patch(patch_checklist_item).delete(delete_checklist_item),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/budget",
            get(get_budget),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/budget/categories",
            post(create_budget_item),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/budget/categories/{item_id}",
            patch(patch_budget_item).delete(delete_budget_item),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-households",
            get(list_households).post(create_household),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-households/import/preview",
            post(import_preview),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-households/import/confirm",
            post(import_confirm),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-households/{household_id}",
            patch(patch_household).delete(delete_household),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-summary",
            get(guest_summary),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/wedding-website",
            get(get_website).put(put_website),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/wishes",
            get(list_wishes),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/wishes/{wish_id}",
            patch(patch_wish),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-photos",
            get(list_guest_photos),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/guest-photos/{photo_id}",
            patch(patch_guest_photo),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/invitation-links",
            get(list_invitation_links).post(create_invitation_link),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/invitation-links/{link_id}",
            delete(delete_invitation_link),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/table-plans",
            get(list_table_plans).post(create_table_plan),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/table-plans/scenarios",
            post(table_scenarios),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/table-plans/{plan_id}",
            put(put_table_plan).delete(delete_table_plan),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/gift-records",
            get(list_gifts).post(create_gift),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/gift-records/{gift_id}",
            patch(patch_gift).delete(delete_gift),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/events/{event_id}/run-of-show",
            get(get_run_of_show).put(put_run_of_show),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/events/{event_id}/run-of-show/shift",
            post(shift_run_of_show),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/documents",
            get(list_documents).post(create_document),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/documents/paperwork-template",
            post(apply_paperwork_template),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/documents/{document_id}",
            patch(patch_document).delete(delete_document),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/moodboard",
            get(list_moodboard),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/moodboard/items",
            post(create_moodboard_item),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/moodboard/items/{item_id}",
            delete(delete_moodboard_item),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/vendor-trackings",
            get(list_vendor_trackings).post(create_vendor_tracking),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/vendor-trackings/{tracking_id}",
            patch(patch_vendor_tracking).delete(delete_vendor_tracking),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/reminders",
            get(list_reminders),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/reminders/run",
            post(run_reminders),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/check-ins",
            get(list_checkins).post(create_checkin),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/check-ins/sync",
            post(sync_checkins),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/check-ins/by-token",
            post(checkin_by_token),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/exports/{kind}",
            get(export_project),
        )
        .route(
            "/api/v1/wedding-projects/{project_id}/data-export",
            get(data_export),
        )
        .route(
            "/api/v1/public/wedding-websites/{slug}",
            get(public_website),
        )
        .route(
            "/api/v1/public/wedding-websites/{slug}/wishes",
            post(public_wish),
        )
        .route("/api/v1/public/invitations/{token}", get(public_invitation))
        .route("/api/v1/public/invitations/{token}/rsvp", post(public_rsvp))
        .route(
            "/api/v1/public/invitations/{token}/guestbook",
            post(public_guestbook),
        )
        .route(
            "/api/v1/public/invitations/{token}/photos",
            post(public_photo),
        )
}

// ---------------------------------------------------------------------------
// Payload helpers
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

fn uuid_of(payload: &Value, key: &str) -> Option<Uuid> {
    s(payload, key).and_then(|raw| Uuid::parse_str(raw).ok())
}

fn public_payload(entity: &PlanningEntity) -> Value {
    let mut payload = entity.payload.clone();
    if let Some(object) = payload.as_object_mut() {
        object.insert("id".to_owned(), json!(entity.id));
        object.insert("projectId".to_owned(), json!(entity.project_id));
        object.insert("createdAt".to_owned(), json!(entity.created_at));
        object.insert("updatedAt".to_owned(), json!(entity.updated_at));
        object.remove("tokenHash");
    }
    payload
}

async fn create_entity(
    state: &AppState,
    kind: &str,
    project_id: Uuid,
    payload: Value,
) -> ApiResult<PlanningEntity> {
    let now = Utc::now();
    state
        .store
        .put_planning_entity(PlanningEntity {
            kind: kind.to_owned(),
            id: Uuid::new_v4(),
            project_id,
            payload,
            created_at: now,
            updated_at: now,
        })
        .await
}

async fn save_entity(state: &AppState, entity: &PlanningEntity) -> ApiResult<PlanningEntity> {
    let mut entity = entity.clone();
    entity.updated_at = Utc::now();
    state.store.put_planning_entity(entity).await
}

async fn list_entities(
    state: &AppState,
    kind: &str,
    project_id: Uuid,
) -> ApiResult<Vec<PlanningEntity>> {
    state.store.planning_entities(kind, project_id).await
}

async fn list_payloads(state: &AppState, kind: &str, project_id: Uuid) -> ApiResult<Vec<Value>> {
    Ok(list_entities(state, kind, project_id)
        .await?
        .iter()
        .filter(|entity| !b(&entity.payload, "deleted"))
        .map(public_payload)
        .collect())
}

async fn find_in_project(
    state: &AppState,
    kind: &str,
    project_id: Uuid,
    id: Uuid,
) -> ApiResult<PlanningEntity> {
    state
        .store
        .planning_entity(kind, id)
        .await?
        .filter(|entity| entity.project_id == project_id && !b(&entity.payload, "deleted"))
        .ok_or_else(ApiError::not_found)
}

/// Shallow-merge a JSON patch object into a payload (null clears a field).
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

fn with_defaults(mut payload: Value, defaults: &Value) -> Value {
    if let (Some(object), Some(default_object)) = (payload.as_object_mut(), defaults.as_object()) {
        for (key, value) in default_object {
            object.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
    payload
}

fn parse_date(raw: Option<&str>) -> Option<NaiveDate> {
    let raw = raw?;
    NaiveDate::parse_from_str(&raw[..raw.len().min(10)], "%Y-%m-%d").ok()
}

fn shift_date(raw: Option<&str>, delta_days: i64) -> Option<String> {
    let date = parse_date(raw)?;
    let shifted = if delta_days >= 0 {
        date.checked_add_days(Days::new(u64::try_from(delta_days).unwrap_or(0)))
    } else {
        date.checked_sub_days(Days::new(u64::try_from(-delta_days).unwrap_or(0)))
    }?;
    Some(shifted.format("%Y-%m-%d").to_string())
}

// ---------------------------------------------------------------------------
// Access control (features #15, #16)
// ---------------------------------------------------------------------------

struct Access {
    project: PlanningEntity,
    role: String,
    permissions: Value,
}

fn full_permissions() -> Value {
    json!({
        "guests": "edit", "checklist": "edit", "schedule": "edit",
        "budget": "edit", "giftBook": "edit", "documents": "edit",
    })
}

fn default_permissions(role: &str) -> Value {
    if role == "partner" {
        full_permissions()
    } else {
        // Family sees guests/checklist/schedule; budget and the gift book
        // stay hidden until the owner grants them (feature #16).
        json!({
            "guests": "view", "checklist": "view", "schedule": "view",
            "budget": "none", "giftBook": "none", "documents": "none",
        })
    }
}

async fn load_access(state: &AppState, project_id: Uuid, user_id: Uuid) -> ApiResult<Access> {
    let project = state
        .store
        .planning_entity(PROJECTS, project_id)
        .await?
        .filter(|entity| !b(&entity.payload, "deleted"))
        .ok_or_else(ApiError::not_found)?;
    if uuid_of(&project.payload, "ownerUserId") == Some(user_id) {
        return Ok(Access {
            project,
            role: "owner".to_owned(),
            permissions: full_permissions(),
        });
    }
    let members = list_entities(state, MEMBERS, project_id).await?;
    let member = members
        .iter()
        .find(|entity| {
            uuid_of(&entity.payload, "userId") == Some(user_id)
                && s(&entity.payload, "status").unwrap_or("active") == "active"
        })
        .ok_or_else(ApiError::not_a_member)?;
    let role = s(&member.payload, "role").unwrap_or("family").to_owned();
    let permissions = member
        .payload
        .get("permissions")
        .cloned()
        .unwrap_or_else(|| default_permissions(&role));
    Ok(Access {
        project,
        role,
        permissions,
    })
}

impl Access {
    fn require(&self, section: &str, edit: bool) -> ApiResult<()> {
        let level = s(&self.permissions, section).unwrap_or("none");
        let allowed = if edit {
            level == "edit"
        } else {
            level == "view" || level == "edit"
        };
        if allowed {
            Ok(())
        } else {
            Err(ApiError::forbidden())
        }
    }

    fn require_owner(&self) -> ApiResult<()> {
        if self.role == "owner" {
            Ok(())
        } else {
            Err(ApiError::forbidden())
        }
    }

    fn project_view(&self) -> Value {
        let mut view = public_payload(&self.project);
        if let Some(object) = view.as_object_mut() {
            object.insert("myRole".to_owned(), json!(self.role));
            object.insert("myPermissions".to_owned(), self.permissions.clone());
            object.remove("ownerUserId");
        }
        view
    }
}

async fn audit_project(
    state: &AppState,
    actor: Uuid,
    action: &str,
    resource_type: &str,
    resource_id: Uuid,
    project_id: Uuid,
) {
    audit::record(
        state,
        None,
        Some(actor),
        action,
        resource_type,
        Some(resource_id.to_string()),
        json!({ "weddingProjectId": project_id }),
    )
    .await;
}

// ---------------------------------------------------------------------------
// Projects, members, events (features #15, #16)
// ---------------------------------------------------------------------------

const PROJECT_FIELDS: &[&str] = &[
    "title",
    "groomName",
    "brideName",
    "weddingDate",
    "region",
    "religion",
    "scale",
    "budgetTotal",
    "notes",
];

async fn create_project(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["title"])?;
    let mut payload = json!({});
    merge_patch(&mut payload, &body, PROJECT_FIELDS);
    payload = with_defaults(
        payload,
        &json!({
            "groomName": "", "brideName": "", "weddingDate": null,
            "region": "mien-bac", "religion": "khong", "scale": "vua",
            "budgetTotal": 0, "notes": "",
        }),
    );
    if let Some(object) = payload.as_object_mut() {
        object.insert("ownerUserId".to_owned(), json!(principal.user_id));
    }
    let id = Uuid::new_v4();
    let now = Utc::now();
    let project = state
        .store
        .put_planning_entity(PlanningEntity {
            kind: PROJECTS.to_owned(),
            id,
            project_id: id,
            payload,
            created_at: now,
            updated_at: now,
        })
        .await?;
    audit_project(
        &state,
        principal.user_id,
        "wedding_project.create",
        "wedding_project",
        id,
        id,
    )
    .await;
    let access = Access {
        project,
        role: "owner".to_owned(),
        permissions: full_permissions(),
    };
    Ok(created(&request_id.0, access.project_view()))
}

async fn list_projects(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let projects = state.store.planning_entities_all(PROJECTS).await?;
    let memberships = state.store.planning_entities_all(MEMBERS).await?;
    let member_project_ids: HashSet<Uuid> = memberships
        .iter()
        .filter(|entity| {
            uuid_of(&entity.payload, "userId") == Some(principal.user_id)
                && s(&entity.payload, "status").unwrap_or("active") == "active"
        })
        .map(|entity| entity.project_id)
        .collect();
    let mut views = Vec::new();
    for project in projects {
        if b(&project.payload, "deleted") {
            continue;
        }
        let mine = uuid_of(&project.payload, "ownerUserId") == Some(principal.user_id)
            || member_project_ids.contains(&project.id);
        if mine {
            if let Ok(access) = load_access(&state, project.id, principal.user_id).await {
                views.push(access.project_view());
            }
        }
    }
    Ok(ok(&request_id.0, views))
}

async fn get_project(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    Ok(ok(&request_id.0, access.project_view()))
}

async fn patch_project(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let mut access = load_access(&state, project_id, principal.user_id).await?;
    if access.role != "owner" && access.role != "partner" {
        return Err(ApiError::forbidden());
    }
    let old_date = s(&access.project.payload, "weddingDate").map(str::to_owned);
    merge_patch(&mut access.project.payload, &body, PROJECT_FIELDS);
    let new_date = s(&access.project.payload, "weddingDate").map(str::to_owned);
    access.project = save_entity(&state, &access.project).await?;
    // Changing the wedding date shifts unfinished checklist items that are
    // anchored to the wedding (not to a specific event) by the same delta;
    // completed items keep their history (feature #17).
    if let (Some(old), Some(new)) = (
        parse_date(old_date.as_deref()),
        parse_date(new_date.as_deref()),
    ) {
        let delta = (new - old).num_days();
        if delta != 0 {
            shift_checklist(&state, project_id, None, delta).await?;
        }
    }
    Ok(ok(&request_id.0, access.project_view()))
}

async fn shift_checklist(
    state: &AppState,
    project_id: Uuid,
    event_id: Option<Uuid>,
    delta_days: i64,
) -> ApiResult<()> {
    for mut item in list_entities(state, CHECKLIST, project_id).await? {
        if s(&item.payload, "status") == Some("done") {
            continue;
        }
        let item_event = uuid_of(&item.payload, "eventId");
        let anchored = match event_id {
            Some(event) => item_event == Some(event),
            None => item_event.is_none(),
        };
        if !anchored {
            continue;
        }
        if let Some(shifted) = shift_date(s(&item.payload, "dueDate"), delta_days) {
            if let Some(object) = item.payload.as_object_mut() {
                object.insert("dueDate".to_owned(), json!(shifted));
            }
            save_entity(state, &item).await?;
        }
    }
    Ok(())
}

async fn list_members(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    let owner_id = uuid_of(&access.project.payload, "ownerUserId");
    let mut views = Vec::new();
    if let Some(owner_id) = owner_id {
        if let Some(owner) = state.store.user_by_id(owner_id).await? {
            views.push(json!({
                "id": owner_id, "userId": owner_id,
                "displayName": owner.display_name, "email": owner.email,
                "role": "owner", "permissions": full_permissions(),
                "status": "active",
            }));
        }
    }
    for member in list_entities(&state, MEMBERS, project_id).await? {
        let mut view = public_payload(&member);
        if let Some(user_id) = uuid_of(&member.payload, "userId") {
            if let Some(user) = state.store.user_by_id(user_id).await? {
                if let Some(object) = view.as_object_mut() {
                    object.insert("displayName".to_owned(), json!(user.display_name));
                    object.insert("email".to_owned(), json!(user.email));
                }
            }
        }
        views.push(view);
    }
    Ok(ok(&request_id.0, views))
}

async fn invite_member(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require_owner()?;
    require_fields(&body, &["identifier"])?;
    require_enum(&body, "role", &["partner", "family"], "family")?;
    let identifier = s(&body, "identifier").unwrap_or_default().trim().to_owned();
    let user = if identifier.contains('@') {
        state.store.user_by_email(&identifier.to_lowercase()).await?
    } else {
        state.store.user_by_phone(&identifier).await?
    }
    .ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "Không tìm thấy tài khoản với email/số điện thoại này. Người được mời cần đăng ký Wedding Hub trước.",
        )
    })?;
    if uuid_of(&access.project.payload, "ownerUserId") == Some(user.id) {
        return Err(ApiError::conflict(
            "ALREADY_OWNER",
            "Người này đã là chủ hồ sơ cưới.",
        ));
    }
    let existing = list_entities(&state, MEMBERS, project_id).await?;
    if existing.iter().any(|entity| {
        uuid_of(&entity.payload, "userId") == Some(user.id)
            && s(&entity.payload, "status").unwrap_or("active") == "active"
    }) {
        return Err(ApiError::conflict(
            "MEMBER_EXISTS",
            "Người này đã tham gia hồ sơ cưới.",
        ));
    }
    let role = s(&body, "role").unwrap_or("family").to_owned();
    let permissions = body
        .get("permissions")
        .cloned()
        .unwrap_or_else(|| default_permissions(&role));
    let member = create_entity(
        &state,
        MEMBERS,
        project_id,
        json!({
            "userId": user.id, "role": role, "permissions": permissions,
            "status": "active", "displayName": user.display_name,
            "email": user.email,
        }),
    )
    .await?;
    let project_title = s(&access.project.payload, "title").unwrap_or("").to_owned();
    let _ = notifications::notify(
        &state,
        user.id,
        None,
        "project_member_invited",
        &[
            ("name", &user.display_name),
            ("projectTitle", &project_title),
            ("role", &role),
        ],
    )
    .await;
    audit_project(
        &state,
        principal.user_id,
        "wedding_project.member_invite",
        "project_member",
        member.id,
        project_id,
    )
    .await;
    Ok(created(&request_id.0, public_payload(&member)))
}

async fn patch_member(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, member_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require_owner()?;
    require_enum(&body, "role", &["partner", "family"], "family")?;
    let mut member = find_in_project(&state, MEMBERS, project_id, member_id).await?;
    merge_patch(
        &mut member.payload,
        &body,
        &["role", "permissions", "status"],
    );
    let member = save_entity(&state, &member).await?;
    audit_project(
        &state,
        principal.user_id,
        "wedding_project.member_update",
        "project_member",
        member_id,
        project_id,
    )
    .await;
    Ok(ok(&request_id.0, public_payload(&member)))
}

async fn delete_member(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, member_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require_owner()?;
    let mut member = find_in_project(&state, MEMBERS, project_id, member_id).await?;
    if let Some(object) = member.payload.as_object_mut() {
        object.insert("status".to_owned(), json!("revoked"));
    }
    save_entity(&state, &member).await?;
    audit_project(
        &state,
        principal.user_id,
        "wedding_project.member_revoke",
        "project_member",
        member_id,
        project_id,
    )
    .await;
    Ok(ok(&request_id.0, json!({ "revoked": true })))
}

const EVENT_FIELDS: &[&str] = &[
    "kind",
    "title",
    "startsAt",
    "endsAt",
    "lunarDateText",
    "venueName",
    "address",
    "mapUrl",
    "notes",
    "sortOrder",
];

async fn list_events(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    let mut events = list_payloads(&state, EVENTS, project_id).await?;
    events.sort_by(|a, b| {
        s(a, "startsAt")
            .unwrap_or("")
            .cmp(s(b, "startsAt").unwrap_or(""))
            .then(i(a, "sortOrder").cmp(&i(b, "sortOrder")))
    });
    Ok(ok(&request_id.0, events))
}

fn event_defaults(body: &Value) -> ApiResult<Value> {
    require_fields(body, &["title"])?;
    require_enum(body, "kind", EVENT_KINDS, "other")?;
    let mut payload = json!({});
    merge_patch(&mut payload, body, EVENT_FIELDS);
    Ok(with_defaults(
        payload,
        &json!({
            "kind": "other", "startsAt": null, "endsAt": null,
            "lunarDateText": "", "venueName": "", "address": "",
            "mapUrl": "", "notes": "", "sortOrder": 0,
        }),
    ))
}

async fn create_event(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    let event = create_entity(&state, EVENTS, project_id, event_defaults(&body)?).await?;
    Ok(created(&request_id.0, public_payload(&event)))
}

async fn patch_event(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, event_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    require_enum(&body, "kind", EVENT_KINDS, "other")?;
    let mut event = find_in_project(&state, EVENTS, project_id, event_id).await?;
    let old_start = s(&event.payload, "startsAt").map(str::to_owned);
    merge_patch(&mut event.payload, &body, EVENT_FIELDS);
    let new_start = s(&event.payload, "startsAt").map(str::to_owned);
    let event = save_entity(&state, &event).await?;
    // Moving one ceremony shifts only its own unfinished checklist items;
    // other ceremonies keep their dates (features #15, #17).
    if let (Some(old), Some(new)) = (
        parse_date(old_start.as_deref()),
        parse_date(new_start.as_deref()),
    ) {
        let delta = (new - old).num_days();
        if delta != 0 {
            shift_checklist(&state, project_id, Some(event_id), delta).await?;
        }
    }
    Ok(ok(&request_id.0, public_payload(&event)))
}

async fn delete_event(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, event_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    let households = list_entities(&state, HOUSEHOLDS, project_id).await?;
    let invited = households.iter().any(|entity| {
        arr(&entity.payload, "eventIds")
            .iter()
            .any(|value| value.as_str() == Some(&event_id.to_string()))
    });
    if invited {
        return Err(ApiError::conflict(
            "EVENT_HAS_GUESTS",
            "Lễ này đang có khách được mời, hãy gỡ khách khỏi lễ trước khi xóa.",
        ));
    }
    let mut event = find_in_project(&state, EVENTS, project_id, event_id).await?;
    if let Some(object) = event.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &event).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

// ---------------------------------------------------------------------------
// Checklist (feature #17)
// ---------------------------------------------------------------------------

/// Built-in checklist templates by region, with religion/scale additions.
/// `daysBefore` counts back from the anchor ceremony (or wedding date);
/// `eventKind` anchors an item to that ceremony when one exists.
fn checklist_template_items(region: &str, religion: &str, scale: &str) -> Vec<Value> {
    let mut items: Vec<Value> = vec![
        json!({"title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "category": "Lịch trình", "daysBefore": 180}),
        json!({"title": "Đặt studio chụp ảnh cưới", "category": "Ảnh cưới", "daysBefore": 150}),
        json!({"title": "Đặt nhà hàng/sảnh tiệc", "category": "Tiệc cưới", "daysBefore": 150}),
        json!({"title": "Chọn váy cưới và áo dài ăn hỏi", "category": "Trang phục", "daysBefore": 120}),
        json!({"title": "Chụp ảnh cưới", "category": "Ảnh cưới", "daysBefore": 90}),
        json!({"title": "Đặt makeup ngày cưới", "category": "Trang điểm", "daysBefore": 90}),
        json!({"title": "Mua nhẫn cưới", "category": "Trang sức", "daysBefore": 75}),
        json!({"title": "Lên danh sách khách mời hai nhà", "category": "Khách mời", "daysBefore": 60}),
        json!({"title": "Đặt xe hoa và xe đón khách", "category": "Di chuyển", "daysBefore": 45}),
        json!({"title": "Chuẩn bị tráp lễ vật ăn hỏi", "category": "Lễ vật", "daysBefore": 45, "eventKind": "an_hoi"}),
        json!({"title": "Gửi thiệp mời và chốt RSVP", "category": "Khách mời", "daysBefore": 30}),
        json!({"title": "Thử váy cưới lần cuối (fitting)", "category": "Trang phục", "daysBefore": 14}),
        json!({"title": "Chốt số bàn với nhà hàng", "category": "Tiệc cưới", "daysBefore": 7}),
        json!({"title": "Tổng duyệt kịch bản rước dâu", "category": "Lịch trình", "daysBefore": 1, "eventKind": "ruoc_dau"}),
        json!({"title": "Chuẩn bị phong bì lì xì đội bê tráp và phụ việc", "category": "Lễ vật", "daysBefore": 1}),
    ];
    match region {
        "mien-trung" => items.extend([
            json!({"title": "Chuẩn bị mâm quả theo phong tục miền Trung", "category": "Lễ vật", "daysBefore": 30, "eventKind": "an_hoi"}),
            json!({"title": "Chốt đội bê mâm quả và trang phục áo dài", "category": "Lễ vật", "daysBefore": 21, "eventKind": "an_hoi"}),
        ]),
        "mien-nam" => items.extend([
            json!({"title": "Chuẩn bị mâm quả sáu/ tám quả và heo quay", "category": "Lễ vật", "daysBefore": 30, "eventKind": "an_hoi"}),
            json!({"title": "Chốt nghi thức lễ gia tiên và người chủ hôn", "category": "Nghi lễ", "daysBefore": 21, "eventKind": "gia_tien"}),
        ]),
        _ => items.extend([
            json!({"title": "Chuẩn bị tráp ăn hỏi (trầu cau, rượu, chè, bánh cốm)", "category": "Lễ vật", "daysBefore": 30, "eventKind": "an_hoi"}),
            json!({"title": "Chốt đội bê tráp và trang phục áo dài", "category": "Lễ vật", "daysBefore": 21, "eventKind": "an_hoi"}),
        ]),
    }
    match religion {
        "phat-giao" => items.extend([
            json!({"title": "Đăng ký lễ hằng thuận tại chùa", "category": "Nghi lễ", "daysBefore": 60}),
            json!({"title": "Chuẩn bị lễ vật cúng Phật và gia tiên", "category": "Nghi lễ", "daysBefore": 7, "eventKind": "gia_tien"}),
        ]),
        "cong-giao" => items.extend([
            json!({"title": "Học giáo lý hôn nhân và nộp hồ sơ tại giáo xứ", "category": "Nghi lễ", "daysBefore": 90}),
            json!({"title": "Chốt lịch lễ cưới tại nhà thờ và người đỡ đầu", "category": "Nghi lễ", "daysBefore": 60}),
        ]),
        _ => {}
    }
    match scale {
        "lon" => items.extend([
            json!({"title": "Thuê wedding planner điều phối ngày cưới", "category": "Lịch trình", "daysBefore": 120}),
            json!({"title": "Chốt phương án đón khách và bãi đỗ xe quy mô lớn", "category": "Tiệc cưới", "daysBefore": 30}),
        ]),
        "nho" => items.push(
            json!({"title": "Chốt thực đơn tiệc thân mật và số bàn dự phòng", "category": "Tiệc cưới", "daysBefore": 21}),
        ),
        _ => {}
    }
    items
}

async fn list_checklist(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", false)?;
    let mut items = list_payloads(&state, CHECKLIST, project_id).await?;
    items.sort_by(|a, b| {
        s(a, "dueDate")
            .unwrap_or("9999")
            .cmp(s(b, "dueDate").unwrap_or("9999"))
    });
    Ok(ok(&request_id.0, items))
}

async fn apply_checklist_template(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", true)?;
    let region = s(&body, "region")
        .unwrap_or_else(|| s(&access.project.payload, "region").unwrap_or("mien-bac"))
        .to_owned();
    let religion = s(&body, "religion")
        .unwrap_or_else(|| s(&access.project.payload, "religion").unwrap_or("khong"))
        .to_owned();
    let scale = s(&body, "scale")
        .unwrap_or_else(|| s(&access.project.payload, "scale").unwrap_or("vua"))
        .to_owned();
    let template_code = format!("{region}-{religion}-{scale}");
    let events = list_entities(&state, EVENTS, project_id).await?;
    let wedding_date = parse_date(s(&access.project.payload, "weddingDate"));
    let existing = list_entities(&state, CHECKLIST, project_id).await?;
    let existing_titles: HashSet<String> = existing
        .iter()
        .filter(|entity| s(&entity.payload, "templateCode") == Some(template_code.as_str()))
        .filter_map(|entity| s(&entity.payload, "title").map(str::to_owned))
        .collect();

    let mut created_items = Vec::new();
    let mut previous_id: Option<Uuid> = None;
    for template_item in checklist_template_items(&region, &religion, &scale) {
        let title = s(&template_item, "title").unwrap_or_default().to_owned();
        if existing_titles.contains(&title) {
            continue;
        }
        let anchor_event = s(&template_item, "eventKind").and_then(|kind| {
            events
                .iter()
                .find(|entity| s(&entity.payload, "kind") == Some(kind))
        });
        let anchor_date = anchor_event
            .and_then(|entity| parse_date(s(&entity.payload, "startsAt")))
            .or(wedding_date);
        let days_before = i(&template_item, "daysBefore");
        let due_date = anchor_date.and_then(|date| {
            date.checked_sub_days(Days::new(u64::try_from(days_before.max(0)).unwrap_or(0)))
                .map(|due| due.format("%Y-%m-%d").to_string())
        });
        let item = create_entity(
            &state,
            CHECKLIST,
            project_id,
            json!({
                "title": title,
                "category": s(&template_item, "category").unwrap_or("Chung"),
                "dueDate": due_date,
                "status": "todo",
                "assigneeUserId": null,
                "assigneeName": "",
                "dependsOnId": previous_id,
                "eventId": anchor_event.map(|entity| entity.id),
                "notes": "",
                "daysBefore": days_before,
                "templateCode": template_code,
            }),
        )
        .await?;
        previous_id = Some(item.id);
        created_items.push(public_payload(&item));
    }
    Ok(created(
        &request_id.0,
        json!({ "created": created_items.len(), "items": created_items }),
    ))
}

const CHECKLIST_FIELDS: &[&str] = &[
    "title",
    "category",
    "dueDate",
    "status",
    "assigneeUserId",
    "assigneeName",
    "dependsOnId",
    "eventId",
    "notes",
];

async fn create_checklist_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", true)?;
    require_fields(&body, &["title"])?;
    require_enum(&body, "status", &["todo", "doing", "done"], "todo")?;
    let mut payload = json!({});
    merge_patch(&mut payload, &body, CHECKLIST_FIELDS);
    payload = with_defaults(
        payload,
        &json!({
            "category": "Chung", "dueDate": null, "status": "todo",
            "assigneeUserId": null, "assigneeName": "", "dependsOnId": null,
            "eventId": null, "notes": "", "daysBefore": null,
            "templateCode": null,
        }),
    );
    let item = create_entity(&state, CHECKLIST, project_id, payload).await?;
    Ok(created(&request_id.0, public_payload(&item)))
}

async fn patch_checklist_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, item_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", true)?;
    require_enum(&body, "status", &["todo", "doing", "done"], "todo")?;
    let mut item = find_in_project(&state, CHECKLIST, project_id, item_id).await?;
    merge_patch(&mut item.payload, &body, CHECKLIST_FIELDS);
    let item = save_entity(&state, &item).await?;
    Ok(ok(&request_id.0, public_payload(&item)))
}

async fn delete_checklist_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, item_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", true)?;
    let mut item = find_in_project(&state, CHECKLIST, project_id, item_id).await?;
    if let Some(object) = item.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &item).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

// ---------------------------------------------------------------------------
// Budget (feature #18)
// ---------------------------------------------------------------------------

const BUDGET_FIELDS: &[&str] = &[
    "category",
    "title",
    "payer",
    "estimated",
    "quoted",
    "signed",
    "paid",
    "dueDate",
    "notes",
    "vendorTrackingId",
];

fn budget_item_view(mut item: Value) -> Value {
    // Owed is what is still payable under signed amounts; a quote alone
    // is not a debt yet.
    let owed = (i(&item, "signed") - i(&item, "paid")).max(0);
    if let Some(object) = item.as_object_mut() {
        object.insert("owed".to_owned(), json!(owed));
    }
    item
}

fn budget_summary(items: &[Value], budget_total: i64) -> Value {
    let mut totals = Map::new();
    for key in ["estimated", "quoted", "signed", "paid", "owed"] {
        totals.insert(
            key.to_owned(),
            json!(items.iter().map(|item| i(item, key)).sum::<i64>()),
        );
    }
    let mut by_payer = Map::new();
    for payer in ["groom_family", "bride_family", "couple", "shared"] {
        let payer_items: Vec<&Value> = items
            .iter()
            .filter(|item| s(item, "payer").unwrap_or("shared") == payer)
            .collect();
        by_payer.insert(
            payer.to_owned(),
            json!({
                "estimated": payer_items.iter().map(|item| i(item, "estimated")).sum::<i64>(),
                "signed": payer_items.iter().map(|item| i(item, "signed")).sum::<i64>(),
                "paid": payer_items.iter().map(|item| i(item, "paid")).sum::<i64>(),
                "owed": payer_items.iter().map(|item| i(item, "owed")).sum::<i64>(),
            }),
        );
    }
    let estimated = totals.get("estimated").and_then(Value::as_i64).unwrap_or(0);
    let signed = totals.get("signed").and_then(Value::as_i64).unwrap_or(0);
    let over_budget = budget_total > 0 && (estimated > budget_total || signed > budget_total);
    json!({
        "items": items,
        "totals": Value::Object(totals),
        "byPayer": Value::Object(by_payer),
        "budgetTotal": budget_total,
        "overBudget": over_budget,
        "warning": if over_budget {
            json!("Dự toán/đã ký đang vượt tổng ngân sách đã đặt.")
        } else {
            Value::Null
        },
    })
}

async fn budget_items(state: &AppState, project_id: Uuid) -> ApiResult<Vec<Value>> {
    Ok(list_payloads(state, BUDGET, project_id)
        .await?
        .into_iter()
        .map(budget_item_view)
        .collect())
}

async fn get_budget(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("budget", false)?;
    let items = budget_items(&state, project_id).await?;
    Ok(ok(
        &request_id.0,
        budget_summary(&items, i(&access.project.payload, "budgetTotal")),
    ))
}

fn budget_defaults(body: &Value) -> ApiResult<Value> {
    require_fields(body, &["title"])?;
    require_enum(
        body,
        "payer",
        &["groom_family", "bride_family", "couple", "shared"],
        "shared",
    )?;
    for key in ["estimated", "quoted", "signed", "paid"] {
        if i(body, key) < 0 {
            return Err(ApiError::validation(
                key,
                "NEGATIVE",
                "Số tiền không được âm.",
            ));
        }
    }
    let mut payload = json!({});
    merge_patch(&mut payload, body, BUDGET_FIELDS);
    Ok(with_defaults(
        payload,
        &json!({
            "category": "Chung", "payer": "shared", "estimated": 0,
            "quoted": 0, "signed": 0, "paid": 0, "dueDate": null,
            "notes": "", "vendorTrackingId": null,
        }),
    ))
}

async fn create_budget_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("budget", true)?;
    let item = create_entity(&state, BUDGET, project_id, budget_defaults(&body)?).await?;
    Ok(created(
        &request_id.0,
        budget_item_view(public_payload(&item)),
    ))
}

async fn patch_budget_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, item_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("budget", true)?;
    require_enum(
        &body,
        "payer",
        &["groom_family", "bride_family", "couple", "shared"],
        "shared",
    )?;
    let mut item = find_in_project(&state, BUDGET, project_id, item_id).await?;
    merge_patch(&mut item.payload, &body, BUDGET_FIELDS);
    let item = save_entity(&state, &item).await?;
    Ok(ok(&request_id.0, budget_item_view(public_payload(&item))))
}

async fn delete_budget_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, item_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("budget", true)?;
    let mut item = find_in_project(&state, BUDGET, project_id, item_id).await?;
    if let Some(object) = item.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &item).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

// ---------------------------------------------------------------------------
// Guests by household + import (features #19, #20)
// ---------------------------------------------------------------------------

const HOUSEHOLD_FIELDS: &[&str] = &[
    "name",
    "side",
    "relation",
    "priority",
    "phone",
    "email",
    "address",
    "invitedCount",
    "plusOnes",
    "children",
    "vegetarianCount",
    "allergyNotes",
    "eventIds",
    "notes",
];

fn household_defaults(body: &Value) -> ApiResult<Value> {
    require_fields(body, &["name"])?;
    require_enum(body, "side", &["groom", "bride", "both"], "both")?;
    require_enum(body, "priority", &["must", "should", "optional"], "should")?;
    let mut payload = json!({});
    merge_patch(&mut payload, body, HOUSEHOLD_FIELDS);
    Ok(with_defaults(
        payload,
        &json!({
            "side": "both", "relation": "", "priority": "should",
            "phone": "", "email": "", "address": "", "invitedCount": 1,
            "plusOnes": 0, "children": 0, "vegetarianCount": 0,
            "allergyNotes": "", "eventIds": [], "notes": "", "rsvps": [],
        }),
    ))
}

async fn list_households(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, HOUSEHOLDS, project_id).await?,
    ))
}

async fn create_household(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let household =
        create_entity(&state, HOUSEHOLDS, project_id, household_defaults(&body)?).await?;
    Ok(created(&request_id.0, public_payload(&household)))
}

async fn patch_household(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, household_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    require_enum(&body, "side", &["groom", "bride", "both"], "both")?;
    let mut household = find_in_project(&state, HOUSEHOLDS, project_id, household_id).await?;
    merge_patch(&mut household.payload, &body, HOUSEHOLD_FIELDS);
    let household = save_entity(&state, &household).await?;
    Ok(ok(&request_id.0, public_payload(&household)))
}

async fn delete_household(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, household_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let mut household = find_in_project(&state, HOUSEHOLDS, project_id, household_id).await?;
    if let Some(object) = household.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &household).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

fn normalize_key(text: &str) -> String {
    planning_io::transliterate(text)
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

/// Map an import header (Vietnamese or English) to a household field.
fn header_field(header: &str) -> Option<&'static str> {
    match normalize_key(header).as_str() {
        "ten" | "tenho" | "hoten" | "khachmoi" | "name" | "household" => Some("name"),
        "sdt" | "dienthoai" | "sodienthoai" | "phone" => Some("phone"),
        "email" => Some("email"),
        "phia" | "side" | "ben" => Some("side"),
        "quanhe" | "relation" => Some("relation"),
        "uutien" | "priority" => Some("priority"),
        "diachi" | "address" => Some("address"),
        "songuoi" | "soluong" | "invitedcount" | "guests" => Some("invitedCount"),
        "dibo" | "dike" | "plusones" => Some("plusOnes"),
        "treem" | "children" => Some("children"),
        "anchay" | "vegetarian" | "vegetariancount" => Some("vegetarianCount"),
        "diung" | "allergy" | "allergynotes" => Some("allergyNotes"),
        "ghichu" | "notes" | "note" => Some("notes"),
        _ => None,
    }
}

fn import_row_to_household(headers: &[String], row: &[String], mapping: &Value) -> Value {
    let mut data = Map::new();
    for (index, header) in headers.iter().enumerate() {
        let field = mapping
            .get(header)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| header_field(header).map(str::to_owned));
        let Some(field) = field else { continue };
        let raw = row.get(index).cloned().unwrap_or_default();
        let value = match field.as_str() {
            "invitedCount" | "plusOnes" | "children" | "vegetarianCount" => {
                json!(raw.parse::<i64>().unwrap_or(0))
            }
            "side" => {
                let normalized = normalize_key(&raw);
                json!(match normalized.as_str() {
                    "trai" | "nhatrai" | "groom" => "groom",
                    "gai" | "nhagai" | "bride" => "bride",
                    _ => "both",
                })
            }
            _ => json!(raw),
        };
        data.insert(field, value);
    }
    Value::Object(data)
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values = [255u8; 256];
    for (index, byte) in TABLE.iter().enumerate() {
        values[usize::from(*byte)] = u8::try_from(index).unwrap_or(0);
    }
    let clean: Vec<u8> = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'=')
        .collect();
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        if chunk.len() < 2 {
            return Err("dữ liệu base64 không hợp lệ".to_owned());
        }
        let mut accumulator = 0u32;
        for (position, byte) in chunk.iter().enumerate() {
            let value = values[usize::from(*byte)];
            if value == 255 {
                return Err("dữ liệu base64 không hợp lệ".to_owned());
            }
            accumulator |= u32::from(value) << (18 - 6 * position);
        }
        out.push(u8::try_from((accumulator >> 16) & 0xff).unwrap_or(0));
        if chunk.len() > 2 {
            out.push(u8::try_from((accumulator >> 8) & 0xff).unwrap_or(0));
        }
        if chunk.len() > 3 {
            out.push(u8::try_from(accumulator & 0xff).unwrap_or(0));
        }
    }
    Ok(out)
}

async fn import_preview(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let format = s(&body, "format").unwrap_or("paste");
    let rows = if format == "xlsx" {
        let encoded = s(&body, "contentBase64").unwrap_or_default();
        let bytes = base64_decode(encoded)
            .map_err(|message| ApiError::validation("contentBase64", "INVALID_FILE", &message))?;
        planning_io::parse_xlsx(&bytes)
            .map_err(|message| ApiError::validation("contentBase64", "INVALID_FILE", &message))?
    } else {
        let content = s(&body, "content").unwrap_or_default();
        if content.trim().is_empty() {
            return Err(ApiError::validation(
                "content",
                "REQUIRED",
                "Chưa có nội dung danh sách khách để nhập.",
            ));
        }
        planning_io::parse_delimited(content, if format == "tsv" { Some('\t') } else { None })
    };
    if rows.is_empty() {
        return Err(ApiError::validation(
            "content",
            "EMPTY",
            "Không đọc được dòng nào từ dữ liệu nhập.",
        ));
    }
    let headers = rows[0].clone();
    let mapping = body.get("mapping").cloned().unwrap_or_else(|| json!({}));
    let existing = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let mut seen_phones: HashMap<String, String> = HashMap::new();
    let mut seen_names: HashMap<String, String> = HashMap::new();
    for household in &existing {
        let name = s(household, "name").unwrap_or_default().to_owned();
        let phone = s(household, "phone").unwrap_or_default().trim().to_owned();
        if !phone.is_empty() {
            seen_phones.insert(phone, name.clone());
        }
        seen_names.insert(normalize_key(&name), name);
    }

    let mut preview_rows = Vec::new();
    let (mut valid_count, mut error_count, mut duplicate_count) = (0, 0, 0);
    for (index, row) in rows.iter().skip(1).enumerate() {
        let data = import_row_to_household(&headers, row, &mapping);
        let mut errors = Vec::new();
        let name = s(&data, "name").unwrap_or_default().trim().to_owned();
        if name.is_empty() {
            errors.push("Thiếu tên hộ/khách mời".to_owned());
        }
        let phone = s(&data, "phone").unwrap_or_default().trim().to_owned();
        if !phone.is_empty()
            && (phone.len() < 9 || !phone.chars().all(|ch| ch.is_ascii_digit() || ch == '+'))
        {
            errors.push("Số điện thoại chưa đúng định dạng".to_owned());
        }
        let duplicate_of = if !phone.is_empty() && seen_phones.contains_key(&phone) {
            Some(seen_phones[&phone].clone())
        } else if !name.is_empty() && seen_names.contains_key(&normalize_key(&name)) {
            Some(seen_names[&normalize_key(&name)].clone())
        } else {
            None
        };
        if duplicate_of.is_some() {
            duplicate_count += 1;
        }
        if errors.is_empty() {
            valid_count += 1;
        } else {
            error_count += 1;
        }
        if !phone.is_empty() {
            seen_phones.entry(phone).or_insert_with(|| name.clone());
        }
        if !name.is_empty() {
            seen_names.entry(normalize_key(&name)).or_insert(name);
        }
        preview_rows.push(json!({
            "rowNumber": index + 2,
            "data": data,
            "errors": errors,
            "duplicateOf": duplicate_of,
        }));
    }
    Ok(ok(
        &request_id.0,
        json!({
            "headers": headers,
            "rows": preview_rows,
            "validCount": valid_count,
            "errorCount": error_count,
            "duplicateCount": duplicate_count,
        }),
    ))
}

async fn import_confirm(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let skip_duplicates = b(&body, "skipDuplicates");
    let existing = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let existing_phones: HashSet<String> = existing
        .iter()
        .filter_map(|household| s(household, "phone"))
        .map(|phone| phone.trim().to_owned())
        .filter(|phone| !phone.is_empty())
        .collect();
    let existing_names: HashSet<String> = existing
        .iter()
        .filter_map(|household| s(household, "name"))
        .map(normalize_key)
        .collect();
    let (mut created_count, mut skipped) = (0, 0);
    for row in arr(&body, "rows") {
        let name = s(row, "name").unwrap_or_default().trim();
        if name.is_empty() {
            skipped += 1;
            continue;
        }
        let phone = s(row, "phone").unwrap_or_default().trim();
        let duplicate = (!phone.is_empty() && existing_phones.contains(phone))
            || existing_names.contains(&normalize_key(name));
        if duplicate && skip_duplicates {
            skipped += 1;
            continue;
        }
        create_entity(&state, HOUSEHOLDS, project_id, household_defaults(row)?).await?;
        created_count += 1;
    }
    audit_project(
        &state,
        principal.user_id,
        "guest_households.import",
        "guest_household",
        project_id,
        project_id,
    )
    .await;
    Ok(created(
        &request_id.0,
        json!({ "created": created_count, "skipped": skipped }),
    ))
}

fn rsvp_for(household: &Value, event_id: Uuid) -> Option<&Value> {
    arr(household, "rsvps")
        .iter()
        .find(|rsvp| uuid_of(rsvp, "eventId") == Some(event_id))
}

fn guest_summary_value(households: &[Value], events: &[Value]) -> Value {
    let invited_people: i64 = households.iter().map(|h| i(h, "invitedCount").max(1)).sum();
    let mut by_side = Map::new();
    for side in ["groom", "bride", "both"] {
        let side_households: Vec<&Value> = households
            .iter()
            .filter(|h| s(h, "side").unwrap_or("both") == side)
            .collect();
        by_side.insert(
            side.to_owned(),
            json!({
                "households": side_households.len(),
                "people": side_households.iter().map(|h| i(h, "invitedCount").max(1)).sum::<i64>(),
            }),
        );
    }
    let by_event: Vec<Value> = events
        .iter()
        .filter_map(|event| uuid_of(event, "id").map(|event_id| (event, event_id)))
        .map(|(event, event_id)| {
            let invited: Vec<&Value> = households
                .iter()
                .filter(|household| {
                    arr(household, "eventIds")
                        .iter()
                        .any(|value| value.as_str() == Some(&event_id.to_string()))
                })
                .collect();
            let (mut attending, mut declined, mut pending) = (0i64, 0i64, 0i64);
            for household in &invited {
                match rsvp_for(household, event_id) {
                    Some(rsvp) if s(rsvp, "status") == Some("attending") => {
                        attending += i(rsvp, "attendingCount").max(1);
                    }
                    Some(rsvp) if s(rsvp, "status") == Some("declined") => {
                        declined += i(household, "invitedCount").max(1);
                    }
                    _ => pending += i(household, "invitedCount").max(1),
                }
            }
            json!({
                "eventId": event_id,
                "eventTitle": s(event, "title").unwrap_or_default(),
                "invitedHouseholds": invited.len(),
                "invitedPeople": invited.iter().map(|h| i(h, "invitedCount").max(1)).sum::<i64>(),
                "attending": attending,
                "declined": declined,
                "pending": pending,
            })
        })
        .collect();
    json!({
        "households": households.len(),
        "invitedPeople": invited_people,
        "bySide": Value::Object(by_side),
        "byEvent": by_event,
    })
}

async fn guest_summary(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", false)?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let events = list_payloads(&state, EVENTS, project_id).await?;
    Ok(ok(&request_id.0, guest_summary_value(&households, &events)))
}

// ---------------------------------------------------------------------------
// Wedding website, wishes, guest photos (features #21, #30)
// ---------------------------------------------------------------------------

const WEBSITE_FIELDS: &[&str] = &[
    "slug",
    "template",
    "published",
    "privacy",
    "headline",
    "loveStory",
    "albumUrls",
    "weddingParty",
    "dressCode",
    "faqs",
    "saveTheDateText",
    "giftQr",
];

fn website_defaults() -> Value {
    json!({
        "slug": "", "template": "classic", "published": false,
        "privacy": "public", "headline": "", "loveStory": "",
        "albumUrls": [], "weddingParty": [], "dressCode": "", "faqs": [],
        "saveTheDateText": "",
        "giftQr": {
            "enabled": false, "bankName": "", "accountName": "",
            "accountNumber": "", "qrImageUrl": "", "note": "",
        },
    })
}

async fn website_entity(state: &AppState, project_id: Uuid) -> ApiResult<Option<PlanningEntity>> {
    Ok(list_entities(state, WEBSITES, project_id)
        .await?
        .into_iter()
        .next())
}

async fn get_website(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    let website = website_entity(&state, project_id).await?;
    Ok(ok(
        &request_id.0,
        website.map_or_else(website_defaults, |entity| public_payload(&entity)),
    ))
}

fn valid_slug(slug: &str) -> bool {
    slug.len() >= 3
        && slug.len() <= 80
        && slug
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
}

async fn put_website(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    require_enum(
        &body,
        "template",
        &["classic", "modern", "floral"],
        "classic",
    )?;
    require_enum(&body, "privacy", &["public", "link_only"], "public")?;
    let slug = s(&body, "slug").unwrap_or_default().trim().to_lowercase();
    if b(&body, "published") && !valid_slug(&slug) {
        return Err(ApiError::validation(
            "slug",
            "INVALID_SLUG",
            "Đường dẫn trang cưới cần 3-80 ký tự chữ thường, số hoặc dấu gạch ngang.",
        ));
    }
    if !slug.is_empty() {
        if !valid_slug(&slug) {
            return Err(ApiError::validation(
                "slug",
                "INVALID_SLUG",
                "Đường dẫn trang cưới cần 3-80 ký tự chữ thường, số hoặc dấu gạch ngang.",
            ));
        }
        let taken = state
            .store
            .planning_entities_all(WEBSITES)
            .await?
            .iter()
            .any(|entity| {
                entity.project_id != project_id && s(&entity.payload, "slug") == Some(slug.as_str())
            });
        if taken {
            return Err(ApiError::conflict(
                "SLUG_TAKEN",
                "Đường dẫn trang cưới này đã có cặp đôi khác sử dụng.",
            ));
        }
    }
    let mut body = body;
    if let Some(object) = body.as_object_mut() {
        object.insert("slug".to_owned(), json!(slug));
    }
    let existing = website_entity(&state, project_id).await?;
    let website = if let Some(mut entity) = existing {
        merge_patch(&mut entity.payload, &body, WEBSITE_FIELDS);
        save_entity(&state, &entity).await?
    } else {
        let mut payload = website_defaults();
        merge_patch(&mut payload, &body, WEBSITE_FIELDS);
        create_entity(&state, WEBSITES, project_id, payload).await?
    };
    Ok(ok(&request_id.0, public_payload(&website)))
}

async fn list_wishes(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, WISHES, project_id).await?,
    ))
}

async fn patch_wish(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, wish_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    require_enum(
        &body,
        "status",
        &["pending", "approved", "hidden"],
        "pending",
    )?;
    let mut wish = find_in_project(&state, WISHES, project_id, wish_id).await?;
    merge_patch(&mut wish.payload, &body, &["status"]);
    let wish = save_entity(&state, &wish).await?;
    Ok(ok(&request_id.0, public_payload(&wish)))
}

async fn list_guest_photos(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, PHOTOS, project_id).await?,
    ))
}

async fn patch_guest_photo(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, photo_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    require_enum(
        &body,
        "status",
        &["pending", "approved", "hidden"],
        "pending",
    )?;
    let mut photo = find_in_project(&state, PHOTOS, project_id, photo_id).await?;
    merge_patch(&mut photo.payload, &body, &["status"]);
    let photo = save_entity(&state, &photo).await?;
    Ok(ok(&request_id.0, public_payload(&photo)))
}

// ---------------------------------------------------------------------------
// Invitation links + public guest surface (features #21, #22, #30)
// ---------------------------------------------------------------------------

fn random_hex(bytes: usize) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes * 2);
    for _ in 0..bytes {
        let byte: u8 = rand::random();
        let _ = write!(out, "{byte:02x}");
    }
    out
}

async fn list_invitation_links(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", false)?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let names: HashMap<String, String> = households
        .iter()
        .filter_map(|household| {
            Some((
                s(household, "id")?.to_owned(),
                s(household, "name").unwrap_or_default().to_owned(),
            ))
        })
        .collect();
    let links: Vec<Value> = list_payloads(&state, LINKS, project_id)
        .await?
        .into_iter()
        .map(|mut link| {
            let household_id = s(&link, "householdId").unwrap_or_default().to_owned();
            if let Some(object) = link.as_object_mut() {
                object.insert(
                    "householdName".to_owned(),
                    json!(names.get(&household_id).cloned().unwrap_or_default()),
                );
            }
            link
        })
        .collect();
    Ok(ok(&request_id.0, links))
}

async fn create_invitation_link(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let household_id = uuid_of(&body, "householdId").ok_or_else(|| {
        ApiError::validation("householdId", "REQUIRED", "Chưa chọn hộ khách mời.")
    })?;
    find_in_project(&state, HOUSEHOLDS, project_id, household_id).await?;
    // Regenerating revokes the household's previous active link.
    for mut link in list_entities(&state, LINKS, project_id).await? {
        if uuid_of(&link.payload, "householdId") == Some(household_id)
            && link.payload.get("revokedAt").is_none_or(Value::is_null)
        {
            if let Some(object) = link.payload.as_object_mut() {
                object.insert("revokedAt".to_owned(), json!(Utc::now()));
            }
            save_entity(&state, &link).await?;
        }
    }
    let token = random_hex(24);
    let link = create_entity(
        &state,
        LINKS,
        project_id,
        json!({
            "householdId": household_id,
            "tokenHash": hash_token(&token),
            "revokedAt": null,
            "lastViewedAt": null,
        }),
    )
    .await?;
    let mut view = public_payload(&link);
    if let Some(object) = view.as_object_mut() {
        object.insert("token".to_owned(), json!(token));
        object.insert("path".to_owned(), json!(format!("/thiep/{token}")));
    }
    Ok(created(&request_id.0, view))
}

async fn delete_invitation_link(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, link_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let mut link = find_in_project(&state, LINKS, project_id, link_id).await?;
    if let Some(object) = link.payload.as_object_mut() {
        object.insert("revokedAt".to_owned(), json!(Utc::now()));
    }
    save_entity(&state, &link).await?;
    Ok(ok(&request_id.0, json!({ "revoked": true })))
}

async fn resolve_invitation(
    state: &AppState,
    token: &str,
) -> ApiResult<(PlanningEntity, PlanningEntity, PlanningEntity)> {
    let token_hash = hash_token(token);
    let link = state
        .store
        .planning_entities_all(LINKS)
        .await?
        .into_iter()
        .find(|entity| {
            s(&entity.payload, "tokenHash") == Some(token_hash.as_str())
                && entity.payload.get("revokedAt").is_none_or(Value::is_null)
        })
        .ok_or_else(ApiError::not_found)?;
    let project = state
        .store
        .planning_entity(PROJECTS, link.project_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let household_id = uuid_of(&link.payload, "householdId").ok_or_else(ApiError::not_found)?;
    let household = find_in_project(state, HOUSEHOLDS, link.project_id, household_id).await?;
    Ok((link, project, household))
}

fn project_public_view(project: &PlanningEntity) -> Value {
    json!({
        "title": s(&project.payload, "title").unwrap_or_default(),
        "groomName": s(&project.payload, "groomName").unwrap_or_default(),
        "brideName": s(&project.payload, "brideName").unwrap_or_default(),
        "weddingDate": project.payload.get("weddingDate").cloned().unwrap_or(Value::Null),
    })
}

fn countdown_days(project: &PlanningEntity) -> Option<i64> {
    let wedding_date = parse_date(s(&project.payload, "weddingDate"))?;
    Some((wedding_date - Utc::now().date_naive()).num_days())
}

async fn public_website(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let website = state
        .store
        .planning_entities_all(WEBSITES)
        .await?
        .into_iter()
        .find(|entity| {
            s(&entity.payload, "slug") == Some(slug.as_str()) && b(&entity.payload, "published")
        })
        .ok_or_else(ApiError::not_found)?;
    let project = state
        .store
        .planning_entity(PROJECTS, website.project_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let mut events = list_payloads(&state, EVENTS, website.project_id).await?;
    events.sort_by(|a, b| {
        s(a, "startsAt")
            .unwrap_or("")
            .cmp(s(b, "startsAt").unwrap_or(""))
    });
    let wishes: Vec<Value> = list_payloads(&state, WISHES, website.project_id)
        .await?
        .into_iter()
        .filter(|wish| s(wish, "status") == Some("approved"))
        .collect();
    let photos: Vec<Value> = list_payloads(&state, PHOTOS, website.project_id)
        .await?
        .into_iter()
        .filter(|photo| s(photo, "status") == Some("approved"))
        .collect();
    let mut website_view = public_payload(&website);
    if let Some(object) = website_view.as_object_mut() {
        object.remove("privacy");
        object.remove("projectId");
    }
    Ok(ok(
        &request_id.0,
        json!({
            "project": project_public_view(&project),
            "website": website_view,
            "events": events,
            "wishes": wishes,
            "photos": photos,
            "countdownDays": countdown_days(&project),
        }),
    ))
}

async fn public_wish(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["name", "message"])?;
    let website = state
        .store
        .planning_entities_all(WEBSITES)
        .await?
        .into_iter()
        .find(|entity| {
            s(&entity.payload, "slug") == Some(slug.as_str()) && b(&entity.payload, "published")
        })
        .ok_or_else(ApiError::not_found)?;
    let wish = create_entity(
        &state,
        WISHES,
        website.project_id,
        json!({
            "name": s(&body, "name").unwrap_or_default().trim(),
            "message": s(&body, "message").unwrap_or_default().trim(),
            "status": "pending",
            "source": "website",
        }),
    )
    .await?;
    Ok(created(&request_id.0, public_payload(&wish)))
}

async fn public_invitation(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let (mut link, project, household) = resolve_invitation(&state, &token).await?;
    if let Some(object) = link.payload.as_object_mut() {
        object.insert("lastViewedAt".to_owned(), json!(Utc::now()));
    }
    let _ = save_entity(&state, &link).await;
    let household_view = public_payload(&household);
    let invited_event_ids: HashSet<String> = arr(&household.payload, "eventIds")
        .iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect();
    let mut events: Vec<Value> = list_payloads(&state, EVENTS, link.project_id)
        .await?
        .into_iter()
        .filter(|event| s(event, "id").is_some_and(|id| invited_event_ids.contains(id)))
        .map(|mut event| {
            let event_id = uuid_of(&event, "id").unwrap_or_default();
            let rsvp = rsvp_for(&household_view, event_id).cloned();
            if let Some(object) = event.as_object_mut() {
                object.insert("rsvp".to_owned(), rsvp.unwrap_or(Value::Null));
                object.remove("projectId");
            }
            event
        })
        .collect();
    events.sort_by(|a, b| {
        s(a, "startsAt")
            .unwrap_or("")
            .cmp(s(b, "startsAt").unwrap_or(""))
    });
    let website = website_entity(&state, link.project_id).await?;
    let website_view = website.map_or_else(website_defaults, |entity| {
        let payload = public_payload(&entity);
        json!({
            "template": s(&payload, "template").unwrap_or("classic"),
            "headline": s(&payload, "headline").unwrap_or_default(),
            "albumUrls": payload.get("albumUrls").cloned().unwrap_or_else(|| json!([])),
            "dressCode": s(&payload, "dressCode").unwrap_or_default(),
            "faqs": payload.get("faqs").cloned().unwrap_or_else(|| json!([])),
            "giftQr": payload.get("giftQr").cloned().unwrap_or(Value::Null),
            "slug": s(&payload, "slug").unwrap_or_default(),
        })
    });
    Ok(ok(
        &request_id.0,
        json!({
            "household": {
                "name": s(&household.payload, "name").unwrap_or_default(),
                "invitedCount": i(&household.payload, "invitedCount").max(1),
                "plusOnes": i(&household.payload, "plusOnes"),
                "children": i(&household.payload, "children"),
            },
            "project": project_public_view(&project),
            "website": website_view,
            "events": events,
            "countdownDays": countdown_days(&project),
        }),
    ))
}

async fn public_rsvp(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let (link, _project, mut household) = resolve_invitation(&state, &token).await?;
    let invited_event_ids: HashSet<String> = arr(&household.payload, "eventIds")
        .iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect();
    let mut rsvps: Vec<Value> = arr(&household.payload, "rsvps").to_vec();
    for response in arr(&body, "responses") {
        let event_id = uuid_of(response, "eventId").ok_or_else(|| {
            ApiError::validation("eventId", "REQUIRED", "Chưa chọn lễ để phản hồi.")
        })?;
        if !invited_event_ids.contains(&event_id.to_string()) {
            return Err(ApiError::forbidden());
        }
        require_enum(
            response,
            "status",
            &["attending", "declined", "pending"],
            "pending",
        )?;
        let entry = json!({
            "eventId": event_id,
            "status": s(response, "status").unwrap_or("pending"),
            "attendingCount": i(response, "attendingCount"),
            "childrenCount": i(response, "childrenCount"),
            "vegetarianCount": i(response, "vegetarianCount"),
            "note": s(response, "note").unwrap_or_default(),
            "respondedAt": Utc::now(),
        });
        if let Some(existing) = rsvps
            .iter_mut()
            .find(|rsvp| uuid_of(rsvp, "eventId") == Some(event_id))
        {
            *existing = entry;
        } else {
            rsvps.push(entry);
        }
    }
    if let Some(object) = household.payload.as_object_mut() {
        object.insert("rsvps".to_owned(), json!(rsvps));
    }
    let household = save_entity(&state, &household).await?;
    audit::record(
        &state,
        None,
        None,
        "guest.rsvp",
        "guest_household",
        Some(household.id.to_string()),
        json!({ "weddingProjectId": link.project_id }),
    )
    .await;
    Ok(ok(
        &request_id.0,
        json!({ "rsvps": arr(&household.payload, "rsvps") }),
    ))
}

async fn public_guestbook(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["name", "message"])?;
    let (link, _project, household) = resolve_invitation(&state, &token).await?;
    let wish = create_entity(
        &state,
        WISHES,
        link.project_id,
        json!({
            "name": s(&body, "name").unwrap_or_default().trim(),
            "message": s(&body, "message").unwrap_or_default().trim(),
            "status": "pending",
            "source": "invitation",
            "householdId": household.id,
        }),
    )
    .await?;
    Ok(created(&request_id.0, public_payload(&wish)))
}

async fn public_photo(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_fields(&body, &["imageUrl"])?;
    let image_url = s(&body, "imageUrl").unwrap_or_default().trim();
    let is_data_image = image_url.starts_with("data:image/") && image_url.len() <= 3_000_000;
    if !image_url.starts_with("https://") && !image_url.starts_with("http://") && !is_data_image {
        return Err(ApiError::validation(
            "imageUrl",
            "INVALID_URL",
            "Đường dẫn ảnh chưa hợp lệ.",
        ));
    }
    let (link, _project, household) = resolve_invitation(&state, &token).await?;
    let photo = create_entity(
        &state,
        PHOTOS,
        link.project_id,
        json!({
            "name": s(&body, "name")
                .unwrap_or_else(|| s(&household.payload, "name").unwrap_or_default()),
            "imageUrl": image_url,
            "caption": s(&body, "caption").unwrap_or_default(),
            "status": "pending",
            "householdId": household.id,
        }),
    )
    .await?;
    Ok(created(&request_id.0, public_payload(&photo)))
}

// ---------------------------------------------------------------------------
// Seating (feature #23)
// ---------------------------------------------------------------------------

fn validate_table_plan(plan: &Value) -> ApiResult<()> {
    require_enum(
        plan,
        "scenario",
        &["expected", "guaranteed", "reserve"],
        "expected",
    )?;
    for table in arr(plan, "tables") {
        let capacity = i(table, "capacity");
        if capacity <= 0 {
            return Err(ApiError::validation(
                "tables",
                "INVALID_CAPACITY",
                "Sức chứa mỗi bàn phải lớn hơn 0.",
            ));
        }
    }
    Ok(())
}

fn table_plan_view(mut plan: Value, households: &[Value]) -> Value {
    let people_of: HashMap<String, i64> = households
        .iter()
        .filter_map(|household| {
            Some((
                s(household, "id")?.to_owned(),
                i(household, "invitedCount").max(1),
            ))
        })
        .collect();
    let mut warnings = Vec::new();
    let mut total_people = 0i64;
    if let Some(tables) = plan.get_mut("tables").and_then(Value::as_array_mut) {
        for table in tables.iter_mut() {
            let seated: i64 = arr(table, "householdIds")
                .iter()
                .filter_map(Value::as_str)
                .map(|id| people_of.get(id).copied().unwrap_or(0))
                .sum();
            total_people += seated;
            let capacity = i(table, "capacity");
            if let Some(object) = table.as_object_mut() {
                object.insert("seatedPeople".to_owned(), json!(seated));
                object.insert("overCapacity".to_owned(), json!(seated > capacity));
            }
            if seated > capacity {
                warnings.push(format!(
                    "Bàn {} đang xếp {seated} người, vượt sức chứa {capacity}.",
                    s(table, "name").unwrap_or("")
                ));
            }
        }
    }
    if let Some(object) = plan.as_object_mut() {
        object.insert("totalSeatedPeople".to_owned(), json!(total_people));
        object.insert("warnings".to_owned(), json!(warnings));
    }
    plan
}

async fn list_table_plans(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", false)?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let plans: Vec<Value> = list_payloads(&state, TABLE_PLANS, project_id)
        .await?
        .into_iter()
        .map(|plan| table_plan_view(plan, &households))
        .collect();
    Ok(ok(&request_id.0, plans))
}

async fn create_table_plan(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    require_fields(&body, &["name"])?;
    validate_table_plan(&body)?;
    let mut payload = json!({});
    merge_patch(
        &mut payload,
        &body,
        &["eventId", "name", "scenario", "seatsPerTable", "tables"],
    );
    payload = with_defaults(
        payload,
        &json!({
            "eventId": null, "scenario": "expected", "seatsPerTable": 10,
            "tables": [],
        }),
    );
    let plan = create_entity(&state, TABLE_PLANS, project_id, payload).await?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    Ok(created(
        &request_id.0,
        table_plan_view(public_payload(&plan), &households),
    ))
}

async fn put_table_plan(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, plan_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    validate_table_plan(&body)?;
    let mut plan = find_in_project(&state, TABLE_PLANS, project_id, plan_id).await?;
    merge_patch(
        &mut plan.payload,
        &body,
        &["eventId", "name", "scenario", "seatsPerTable", "tables"],
    );
    let plan = save_entity(&state, &plan).await?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    Ok(ok(
        &request_id.0,
        table_plan_view(public_payload(&plan), &households),
    ))
}

async fn delete_table_plan(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, plan_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let mut plan = find_in_project(&state, TABLE_PLANS, project_id, plan_id).await?;
    if let Some(object) = plan.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &plan).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

/// Table-count scenarios from RSVP (feature #23): expected = confirmed
/// attending; guaranteed = attending + half of the still-pending invited
/// (the number couples typically commit to the venue); reserve = everyone
/// invited who has not declined.
fn seating_scenarios(households: &[Value], event_id: Uuid, seats_per_table: i64) -> Value {
    let seats = seats_per_table.max(1);
    let (mut attending, mut pending, mut declined) = (0i64, 0i64, 0i64);
    for household in households {
        let invited = arr(household, "eventIds")
            .iter()
            .any(|value| value.as_str() == Some(&event_id.to_string()));
        if !invited {
            continue;
        }
        match rsvp_for(household, event_id) {
            Some(rsvp) if s(rsvp, "status") == Some("attending") => {
                attending += i(rsvp, "attendingCount").max(1);
            }
            Some(rsvp) if s(rsvp, "status") == Some("declined") => {
                declined += i(household, "invitedCount").max(1);
            }
            _ => pending += i(household, "invitedCount").max(1),
        }
    }
    let scenario = |people: i64| {
        json!({
            "people": people,
            "tables": (people + seats - 1) / seats,
        })
    };
    json!({
        "eventId": event_id,
        "seatsPerTable": seats,
        "expected": scenario(attending),
        "guaranteed": scenario(attending + (pending + 1) / 2),
        "reserve": scenario(attending + pending),
        "basis": {
            "attending": attending, "pending": pending, "declined": declined,
            "note": "Dự kiến = đã xác nhận; bảo đảm = đã xác nhận + một nửa chưa trả lời; dự phòng = tất cả chưa từ chối.",
        },
    })
}

async fn table_scenarios(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", false)?;
    let event_id = uuid_of(&body, "eventId").ok_or_else(|| {
        ApiError::validation("eventId", "REQUIRED", "Chưa chọn lễ để tính số bàn.")
    })?;
    find_in_project(&state, EVENTS, project_id, event_id).await?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    Ok(ok(
        &request_id.0,
        seating_scenarios(&households, event_id, i(&body, "seatsPerTable")),
    ))
}

// ---------------------------------------------------------------------------
// Gift book (feature #24)
// ---------------------------------------------------------------------------

const GIFT_FIELDS: &[&str] = &[
    "householdId",
    "giverName",
    "side",
    "kind",
    "amount",
    "description",
    "eventId",
    "receivedAt",
    "notes",
];

fn gift_defaults(body: &Value) -> ApiResult<Value> {
    require_fields(body, &["giverName"])?;
    require_enum(body, "side", &["groom", "bride", "both"], "both")?;
    require_enum(body, "kind", &["cash", "gold", "gift", "transfer"], "cash")?;
    if i(body, "amount") < 0 {
        return Err(ApiError::validation(
            "amount",
            "NEGATIVE",
            "Số tiền mừng không được âm.",
        ));
    }
    let mut payload = json!({});
    merge_patch(&mut payload, body, GIFT_FIELDS);
    Ok(with_defaults(
        payload,
        &json!({
            "householdId": null, "side": "both", "kind": "cash",
            "amount": 0, "description": "", "eventId": null,
            "receivedAt": null, "notes": "",
        }),
    ))
}

async fn list_gifts(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("giftBook", false)?;
    let records = list_payloads(&state, GIFTS, project_id).await?;
    let mut cash_by_side = Map::new();
    for side in ["groom", "bride", "both"] {
        cash_by_side.insert(
            side.to_owned(),
            json!(records
                .iter()
                .filter(|record| {
                    s(record, "side").unwrap_or("both") == side
                        && matches!(s(record, "kind"), Some("cash" | "transfer"))
                })
                .map(|record| i(record, "amount"))
                .sum::<i64>()),
        );
    }
    let total_cash: i64 = records
        .iter()
        .filter(|record| matches!(s(record, "kind"), Some("cash" | "transfer")))
        .map(|record| i(record, "amount"))
        .sum();
    Ok(ok(
        &request_id.0,
        json!({
            "records": records,
            "totals": {
                "cashBySide": Value::Object(cash_by_side),
                "totalCash": total_cash,
                "count": records.len(),
            },
        }),
    ))
}

async fn create_gift(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("giftBook", true)?;
    let gift = create_entity(&state, GIFTS, project_id, gift_defaults(&body)?).await?;
    Ok(created(&request_id.0, public_payload(&gift)))
}

async fn patch_gift(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, gift_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("giftBook", true)?;
    let mut gift = find_in_project(&state, GIFTS, project_id, gift_id).await?;
    merge_patch(&mut gift.payload, &body, GIFT_FIELDS);
    let gift = save_entity(&state, &gift).await?;
    Ok(ok(&request_id.0, public_payload(&gift)))
}

async fn delete_gift(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, gift_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("giftBook", true)?;
    let mut gift = find_in_project(&state, GIFTS, project_id, gift_id).await?;
    if let Some(object) = gift.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &gift).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

// ---------------------------------------------------------------------------
// Run of show (feature #25)
// ---------------------------------------------------------------------------

async fn run_of_show_entity(
    state: &AppState,
    project_id: Uuid,
    event_id: Uuid,
) -> ApiResult<Option<PlanningEntity>> {
    Ok(list_entities(state, RUN_OF_SHOW, project_id)
        .await?
        .into_iter()
        .find(|entity| uuid_of(&entity.payload, "eventId") == Some(event_id)))
}

fn run_of_show_view(entity: Option<&PlanningEntity>, event_id: Uuid) -> Value {
    entity.map_or_else(
        || json!({ "eventId": event_id, "items": [] }),
        |entity| {
            json!({
                "eventId": event_id,
                "items": arr(&entity.payload, "items"),
            })
        },
    )
}

async fn get_run_of_show(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, event_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    find_in_project(&state, EVENTS, project_id, event_id).await?;
    let entity = run_of_show_entity(&state, project_id, event_id).await?;
    Ok(ok(
        &request_id.0,
        run_of_show_view(entity.as_ref(), event_id),
    ))
}

fn normalize_cues(items: &[Value]) -> ApiResult<Vec<Value>> {
    let mut cues = Vec::new();
    for (index, item) in items.iter().enumerate() {
        require_fields(item, &["time", "title"])?;
        let time = s(item, "time").unwrap_or_default();
        let valid_time = time.len() == 5
            && time.as_bytes().get(2) == Some(&b':')
            && time[..2].parse::<u32>().is_ok_and(|hour| hour < 24)
            && time[3..].parse::<u32>().is_ok_and(|minute| minute < 60);
        if !valid_time {
            return Err(ApiError::validation(
                "time",
                "INVALID_TIME",
                "Giờ kịch bản cần dạng HH:mm.",
            ));
        }
        cues.push(json!({
            "id": s(item, "id").map_or_else(|| Uuid::new_v4().to_string(), str::to_owned),
            "time": time,
            "title": s(item, "title").unwrap_or_default(),
            "cue": s(item, "cue").unwrap_or_default(),
            "ownerName": s(item, "ownerName").unwrap_or_default(),
            "fallback": s(item, "fallback").unwrap_or_default(),
            "durationMinutes": i(item, "durationMinutes"),
            "sortOrder": i64::try_from(index).unwrap_or(0),
        }));
    }
    cues.sort_by(|a, b| s(a, "time").unwrap_or("").cmp(s(b, "time").unwrap_or("")));
    for (index, cue) in cues.iter_mut().enumerate() {
        if let Some(object) = cue.as_object_mut() {
            object.insert("sortOrder".to_owned(), json!(index));
        }
    }
    Ok(cues)
}

async fn save_run_of_show(
    state: &AppState,
    project_id: Uuid,
    event_id: Uuid,
    items: Vec<Value>,
) -> ApiResult<Value> {
    let existing = run_of_show_entity(state, project_id, event_id).await?;
    let entity = if let Some(mut entity) = existing {
        entity.payload = json!({ "eventId": event_id, "items": items });
        save_entity(state, &entity).await?
    } else {
        create_entity(
            state,
            RUN_OF_SHOW,
            project_id,
            json!({ "eventId": event_id, "items": items }),
        )
        .await?
    };
    Ok(run_of_show_view(Some(&entity), event_id))
}

async fn put_run_of_show(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, event_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    find_in_project(&state, EVENTS, project_id, event_id).await?;
    let cues = normalize_cues(arr(&body, "items"))?;
    Ok(ok(
        &request_id.0,
        save_run_of_show(&state, project_id, event_id, cues).await?,
    ))
}

fn shift_time(time: &str, delta_minutes: i64) -> String {
    let hour: i64 = time[..2].parse().unwrap_or(0);
    let minute: i64 = time[3..].parse().unwrap_or(0);
    let total = (hour * 60 + minute + delta_minutes).rem_euclid(24 * 60);
    format!("{:02}:{:02}", total / 60, total % 60)
}

async fn shift_run_of_show(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, event_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    find_in_project(&state, EVENTS, project_id, event_id).await?;
    let from_item_id = s(&body, "fromItemId").unwrap_or_default().to_owned();
    let delta = i(&body, "deltaMinutes");
    let entity = run_of_show_entity(&state, project_id, event_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let mut items: Vec<Value> = arr(&entity.payload, "items").to_vec();
    items.sort_by(|a, b| s(a, "time").unwrap_or("").cmp(s(b, "time").unwrap_or("")));
    let start = items
        .iter()
        .position(|item| s(item, "id") == Some(from_item_id.as_str()))
        .ok_or_else(ApiError::not_found)?;
    // Cascade: the chosen cue and every later cue move by the same delta.
    for item in items.iter_mut().skip(start) {
        let shifted = shift_time(s(item, "time").unwrap_or("00:00"), delta);
        if let Some(object) = item.as_object_mut() {
            object.insert("time".to_owned(), json!(shifted));
        }
    }
    let cues = normalize_cues(&items)?;
    Ok(ok(
        &request_id.0,
        save_run_of_show(&state, project_id, event_id, cues).await?,
    ))
}

// ---------------------------------------------------------------------------
// Documents + paperwork (feature #26), moodboard (#27), vendors (#33)
// ---------------------------------------------------------------------------

const DOCUMENT_FIELDS: &[&str] = &[
    "title", "kind", "status", "mediaId", "url", "notes", "dueDate",
];

fn document_defaults(body: &Value) -> ApiResult<Value> {
    require_fields(body, &["title"])?;
    require_enum(
        body,
        "kind",
        &["paperwork", "contract", "quote", "invoice", "other"],
        "other",
    )?;
    require_enum(body, "status", &["todo", "ready", "done"], "todo")?;
    let mut payload = json!({});
    merge_patch(&mut payload, body, DOCUMENT_FIELDS);
    Ok(with_defaults(
        payload,
        &json!({
            "kind": "other", "status": "todo", "mediaId": null, "url": "",
            "notes": "", "dueDate": null,
        }),
    ))
}

async fn list_documents(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("documents", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, DOCUMENTS, project_id).await?,
    ))
}

async fn create_document(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("documents", true)?;
    let document = create_entity(&state, DOCUMENTS, project_id, document_defaults(&body)?).await?;
    Ok(created(&request_id.0, public_payload(&document)))
}

async fn apply_paperwork_template(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("documents", true)?;
    // Reference checklist only — the system does not give legal advice;
    // couples confirm the current requirements with their local authority.
    let titles = [
        "CCCD/căn cước của cô dâu và chú rể",
        "Giấy xác nhận tình trạng hôn nhân (nếu đăng ký khác nơi cư trú)",
        "Tờ khai đăng ký kết hôn",
        "Giấy khám sức khỏe tiền hôn nhân (nếu cơ quan yêu cầu)",
        "Bản sao giấy khai sinh (nếu được yêu cầu đối chiếu)",
        "Ảnh thẻ hai vợ chồng theo yêu cầu của cơ quan đăng ký",
    ];
    let existing: HashSet<String> = list_payloads(&state, DOCUMENTS, project_id)
        .await?
        .iter()
        .filter_map(|document| s(document, "title").map(str::to_owned))
        .collect();
    let mut created_documents = Vec::new();
    for title in titles {
        if existing.contains(title) {
            continue;
        }
        let document = create_entity(
            &state,
            DOCUMENTS,
            project_id,
            json!({
                "title": title, "kind": "paperwork", "status": "todo",
                "mediaId": null, "url": "",
                "notes": "Danh sách tham khảo, xác nhận yêu cầu hiện hành với cơ quan đăng ký kết hôn.",
                "dueDate": null,
            }),
        )
        .await?;
        created_documents.push(public_payload(&document));
    }
    Ok(created(
        &request_id.0,
        json!({ "created": created_documents.len(), "documents": created_documents }),
    ))
}

async fn patch_document(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, document_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("documents", true)?;
    require_enum(&body, "status", &["todo", "ready", "done"], "todo")?;
    let mut document = find_in_project(&state, DOCUMENTS, project_id, document_id).await?;
    merge_patch(&mut document.payload, &body, DOCUMENT_FIELDS);
    let document = save_entity(&state, &document).await?;
    Ok(ok(&request_id.0, public_payload(&document)))
}

async fn delete_document(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, document_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("documents", true)?;
    let mut document = find_in_project(&state, DOCUMENTS, project_id, document_id).await?;
    if let Some(object) = document.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &document).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

async fn list_moodboard(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, MOODBOARD, project_id).await?,
    ))
}

async fn create_moodboard_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    require_enum(
        &body,
        "kind",
        &["image", "color", "note", "decision"],
        "note",
    )?;
    require_fields(&body, &["title"])?;
    let user = state.store.user_by_id(principal.user_id).await?;
    let mut payload = json!({});
    merge_patch(
        &mut payload,
        &body,
        &["kind", "title", "imageUrl", "colorHex", "note"],
    );
    payload = with_defaults(
        payload,
        &json!({
            "kind": "note", "imageUrl": "", "colorHex": "", "note": "",
            "createdByName": user.map_or_else(String::new, |user| user.display_name),
        }),
    );
    let item = create_entity(&state, MOODBOARD, project_id, payload).await?;
    Ok(created(&request_id.0, public_payload(&item)))
}

async fn delete_moodboard_item(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, item_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    let mut item = find_in_project(&state, MOODBOARD, project_id, item_id).await?;
    if let Some(object) = item.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &item).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

const VENDOR_FIELDS: &[&str] = &[
    "categoryCode",
    "categoryName",
    "vendorName",
    "status",
    "contactName",
    "phone",
    "notes",
    "budgetItemId",
];

fn vendor_defaults(body: &Value) -> ApiResult<Value> {
    require_fields(body, &["categoryName"])?;
    require_enum(
        body,
        "status",
        &["todo", "shortlisted", "quoted", "booked", "done"],
        "todo",
    )?;
    let mut payload = json!({});
    merge_patch(&mut payload, body, VENDOR_FIELDS);
    Ok(with_defaults(
        payload,
        &json!({
            "categoryCode": "", "vendorName": "", "status": "todo",
            "contactName": "", "phone": "", "notes": "",
            "budgetItemId": null,
        }),
    ))
}

async fn list_vendor_trackings(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, VENDORS, project_id).await?,
    ))
}

async fn create_vendor_tracking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    let tracking = create_entity(&state, VENDORS, project_id, vendor_defaults(&body)?).await?;
    Ok(created(&request_id.0, public_payload(&tracking)))
}

async fn patch_vendor_tracking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, tracking_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    require_enum(
        &body,
        "status",
        &["todo", "shortlisted", "quoted", "booked", "done"],
        "todo",
    )?;
    let mut tracking = find_in_project(&state, VENDORS, project_id, tracking_id).await?;
    merge_patch(&mut tracking.payload, &body, VENDOR_FIELDS);
    let tracking = save_entity(&state, &tracking).await?;
    Ok(ok(&request_id.0, public_payload(&tracking)))
}

async fn delete_vendor_tracking(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, tracking_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("schedule", true)?;
    let mut tracking = find_in_project(&state, VENDORS, project_id, tracking_id).await?;
    if let Some(object) = tracking.payload.as_object_mut() {
        object.insert("deleted".to_owned(), json!(true));
    }
    save_entity(&state, &tracking).await?;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

// ---------------------------------------------------------------------------
// Reminders (feature #28), check-in (#29)
// ---------------------------------------------------------------------------

async fn upcoming_deadlines(
    state: &AppState,
    project_id: Uuid,
    within_days: i64,
) -> ApiResult<Vec<Value>> {
    let today = Utc::now().date_naive();
    let horizon = today
        .checked_add_days(Days::new(u64::try_from(within_days.max(0)).unwrap_or(0)))
        .unwrap_or(today);
    let mut upcoming = Vec::new();
    let mut push = |kind: &str, id: &str, title: &str, due: Option<&str>| {
        if let Some(due_date) = parse_date(due) {
            if due_date <= horizon {
                upcoming.push(json!({
                    "kind": kind,
                    "id": id,
                    "title": title,
                    "dueDate": due_date.format("%Y-%m-%d").to_string(),
                    "daysLeft": (due_date - today).num_days(),
                }));
            }
        }
    };
    for item in list_payloads(state, CHECKLIST, project_id).await? {
        if s(&item, "status") != Some("done") {
            push(
                "checklist",
                s(&item, "id").unwrap_or_default(),
                s(&item, "title").unwrap_or_default(),
                s(&item, "dueDate"),
            );
        }
    }
    for item in budget_items(state, project_id).await? {
        if i(&item, "owed") > 0 {
            push(
                "payment",
                s(&item, "id").unwrap_or_default(),
                s(&item, "title").unwrap_or_default(),
                s(&item, "dueDate"),
            );
        }
    }
    for document in list_payloads(state, DOCUMENTS, project_id).await? {
        if s(&document, "status") != Some("done") {
            push(
                "document",
                s(&document, "id").unwrap_or_default(),
                s(&document, "title").unwrap_or_default(),
                s(&document, "dueDate"),
            );
        }
    }
    upcoming.sort_by(|a, b| {
        s(a, "dueDate")
            .unwrap_or("")
            .cmp(s(b, "dueDate").unwrap_or(""))
    });
    Ok(upcoming)
}

async fn list_reminders(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", false)?;
    Ok(ok(
        &request_id.0,
        json!({ "upcoming": upcoming_deadlines(&state, project_id, 30).await? }),
    ))
}

async fn run_reminders(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("checklist", true)?;
    let within_days = if i(&body, "withinDays") > 0 {
        i(&body, "withinDays")
    } else {
        7
    };
    let (created_count, skipped) =
        run_reminders_for_project(&state, &access, project_id, within_days).await?;
    Ok(ok(
        &request_id.0,
        json!({ "created": created_count, "skipped": skipped }),
    ))
}

/// Send due-deadline reminders for one project through the notification
/// outbox, deduped per deadline+due date. Used by the manual endpoint
/// and the background worker (feature #28).
async fn run_reminders_for_project(
    state: &AppState,
    access: &Access,
    project_id: Uuid,
    within_days: i64,
) -> ApiResult<(i64, i64)> {
    let deadlines = upcoming_deadlines(state, project_id, within_days).await?;
    let sent: HashSet<String> = list_payloads(state, REMINDER_LOGS, project_id)
        .await?
        .iter()
        .filter_map(|log| s(log, "dedupeKey").map(str::to_owned))
        .collect();
    // Recipients: owner + active members who can see the checklist.
    let mut recipients = vec![uuid_of(&access.project.payload, "ownerUserId")];
    for member in list_entities(state, MEMBERS, project_id).await? {
        if s(&member.payload, "status").unwrap_or("active") == "active" {
            recipients.push(uuid_of(&member.payload, "userId"));
        }
    }
    let (mut created_count, mut skipped) = (0, 0);
    for deadline in &deadlines {
        let dedupe_key = format!(
            "{}:{}:{}",
            s(deadline, "kind").unwrap_or_default(),
            s(deadline, "id").unwrap_or_default(),
            s(deadline, "dueDate").unwrap_or_default()
        );
        if sent.contains(&dedupe_key) {
            skipped += 1;
            continue;
        }
        for recipient in recipients.iter().flatten() {
            notifications::notify(
                state,
                *recipient,
                None,
                "planning_reminder",
                &[
                    ("title", s(deadline, "title").unwrap_or_default()),
                    ("dueDate", s(deadline, "dueDate").unwrap_or_default()),
                ],
            )
            .await?;
        }
        create_entity(
            state,
            REMINDER_LOGS,
            project_id,
            json!({ "dedupeKey": dedupe_key, "sentAt": Utc::now() }),
        )
        .await?;
        created_count += 1;
    }
    Ok((created_count, skipped))
}

/// Background reminder worker (feature #28): every 6 hours, scan all
/// wedding projects and notify owners/members about deadlines due
/// within 7 days. Dedupe logs make restarts and overlaps harmless.
pub fn spawn_reminder_worker(state: AppState) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_hours(6));
        loop {
            interval.tick().await;
            let projects = match state.store.planning_entities_all(PROJECTS).await {
                Ok(projects) => projects,
                Err(error) => {
                    tracing::warn!(%error, "reminder worker could not list projects");
                    continue;
                }
            };
            for project in projects {
                if b(&project.payload, "deleted") {
                    continue;
                }
                let Some(owner_id) = uuid_of(&project.payload, "ownerUserId") else {
                    continue;
                };
                if let Ok(access) = load_access(&state, project.id, owner_id).await {
                    if let Err(error) =
                        run_reminders_for_project(&state, &access, project.id, 7).await
                    {
                        tracing::warn!(%error, project_id = %project.id, "reminder run failed");
                    }
                }
            }
        }
    });
}

async fn record_checkin(
    state: &AppState,
    project_id: Uuid,
    body: &Value,
    actor: Uuid,
) -> ApiResult<Value> {
    let household_id = uuid_of(body, "householdId").ok_or_else(|| {
        ApiError::validation("householdId", "REQUIRED", "Chưa chọn hộ khách để check-in.")
    })?;
    let event_id = uuid_of(body, "eventId")
        .ok_or_else(|| ApiError::validation("eventId", "REQUIRED", "Chưa chọn lễ để check-in."))?;
    let household = find_in_project(state, HOUSEHOLDS, project_id, household_id).await?;
    find_in_project(state, EVENTS, project_id, event_id).await?;
    let client_id = s(body, "clientId").unwrap_or_default().to_owned();
    // Idempotent for offline queues: same clientId, or same household+event,
    // returns the existing record instead of double-counting arrivals.
    let existing = list_entities(state, CHECKINS, project_id).await?;
    if let Some(found) = existing.iter().find(|entity| {
        (!client_id.is_empty() && s(&entity.payload, "clientId") == Some(client_id.as_str()))
            || (uuid_of(&entity.payload, "householdId") == Some(household_id)
                && uuid_of(&entity.payload, "eventId") == Some(event_id))
    }) {
        let mut view = public_payload(found);
        if let Some(object) = view.as_object_mut() {
            object.insert("duplicate".to_owned(), json!(true));
        }
        return Ok(view);
    }
    let checkin = create_entity(
        state,
        CHECKINS,
        project_id,
        json!({
            "householdId": household_id,
            "householdName": s(&household.payload, "name").unwrap_or_default(),
            "eventId": event_id,
            "method": s(body, "method").unwrap_or("manual"),
            "arrivedCount": i(body, "arrivedCount").max(1),
            "clientId": client_id,
            "checkedInBy": actor,
            "checkedInAt": s(body, "checkedInAt")
                .map_or_else(|| Utc::now().to_rfc3339(), str::to_owned),
        }),
    )
    .await?;
    let mut view = public_payload(&checkin);
    if let Some(object) = view.as_object_mut() {
        object.insert("duplicate".to_owned(), json!(false));
    }
    Ok(view)
}

async fn create_checkin(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let view = record_checkin(&state, project_id, &body, principal.user_id).await?;
    Ok(created(&request_id.0, view))
}

/// Check in by scanning the QR/link on the guest's invitation: the token
/// resolves the household, staff only pick the ceremony (feature #29).
async fn checkin_by_token(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let raw_token = s(&body, "token").unwrap_or_default().trim();
    // Accept a full invitation URL as scanned from a QR code.
    let token = raw_token
        .rsplit("/thiep/")
        .next()
        .unwrap_or(raw_token)
        .trim_matches('/');
    let (link, _project, household) = resolve_invitation(&state, token).await?;
    if link.project_id != project_id {
        return Err(ApiError::forbidden());
    }
    let mut payload = body.clone();
    if let Some(object) = payload.as_object_mut() {
        object.insert("householdId".to_owned(), json!(household.id));
        object.insert("method".to_owned(), json!("qr"));
    }
    let view = record_checkin(&state, project_id, &payload, principal.user_id).await?;
    Ok(created(&request_id.0, view))
}

async fn sync_checkins(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", true)?;
    let mut results = Vec::new();
    let (mut synced, mut duplicates, mut failed) = (0, 0, 0);
    for item in arr(&body, "items") {
        match record_checkin(&state, project_id, item, principal.user_id).await {
            Ok(view) => {
                if b(&view, "duplicate") {
                    duplicates += 1;
                } else {
                    synced += 1;
                }
                results.push(view);
            }
            Err(error) => {
                failed += 1;
                results.push(json!({ "error": error.code, "clientId": s(item, "clientId") }));
            }
        }
    }
    Ok(ok(
        &request_id.0,
        json!({
            "synced": synced, "duplicates": duplicates, "failed": failed,
            "results": results,
        }),
    ))
}

async fn list_checkins(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require("guests", false)?;
    Ok(ok(
        &request_id.0,
        list_payloads(&state, CHECKINS, project_id).await?,
    ))
}

// ---------------------------------------------------------------------------
// Overview (#34), lunar (#31), exports (#32), data export
// ---------------------------------------------------------------------------

async fn overview(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    let mut events = list_payloads(&state, EVENTS, project_id).await?;
    events.sort_by(|a, b| {
        s(a, "startsAt")
            .unwrap_or("")
            .cmp(s(b, "startsAt").unwrap_or(""))
    });
    let checklist = list_payloads(&state, CHECKLIST, project_id).await?;
    let today = Utc::now().date_naive();
    let done = checklist
        .iter()
        .filter(|item| s(item, "status") == Some("done"))
        .count();
    let overdue = checklist
        .iter()
        .filter(|item| {
            s(item, "status") != Some("done")
                && parse_date(s(item, "dueDate")).is_some_and(|due| due < today)
        })
        .count();
    let upcoming = upcoming_deadlines(&state, project_id, 14).await?;
    let budget = if access.require("budget", false).is_ok() {
        let items = budget_items(&state, project_id).await?;
        Some(budget_summary(
            &items,
            i(&access.project.payload, "budgetTotal"),
        ))
    } else {
        None
    };
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let guests = guest_summary_value(&households, &events);
    let vendors = list_payloads(&state, VENDORS, project_id).await?;
    let without_vendor: Vec<Value> = vendors
        .iter()
        .filter(|vendor| !matches!(s(vendor, "status"), Some("booked" | "done")))
        .cloned()
        .collect();
    let lunar_date = parse_date(s(&access.project.payload, "weddingDate")).map(|date| {
        let lunar = lunar::solar_to_lunar(date);
        json!({
            "day": lunar.day, "month": lunar.month, "year": lunar.year,
            "leap": lunar.leap, "canChiYear": lunar::can_chi_year(lunar.year),
        })
    });
    Ok(ok(
        &request_id.0,
        json!({
            "project": access.project_view(),
            "events": events,
            "checklist": {
                "total": checklist.len(),
                "done": done,
                "overdue": overdue,
                "upcoming": upcoming,
            },
            "budget": budget,
            "guests": guests,
            "vendors": {
                "total": vendors.len(),
                "withoutVendor": without_vendor,
            },
            "countdownDays": countdown_days(&access.project),
            "lunarDate": lunar_date,
        }),
    ))
}

#[derive(Debug, Deserialize)]
struct LunarQuery {
    date: Option<String>,
}

async fn lunar_calendar(
    Query(query): Query<LunarQuery>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let date = query
        .date
        .as_deref()
        .and_then(|raw| parse_date(Some(raw)))
        .unwrap_or_else(|| Utc::now().date_naive());
    let lunar = lunar::solar_to_lunar(date);
    Ok(ok(
        &request_id.0,
        json!({
            "solar": date.format("%Y-%m-%d").to_string(),
            "lunar": {
                "day": lunar.day, "month": lunar.month, "year": lunar.year,
                "leap": lunar.leap,
            },
            "canChiYear": lunar::can_chi_year(lunar.year),
            "note": "Thông tin lịch âm tham khảo, gia đình tự xác nhận ngày giờ nghi lễ.",
        }),
    ))
}

#[derive(Debug, Deserialize)]
struct ExportQuery {
    format: Option<String>,
}

fn export_rows(
    kind: &str,
    checklist: &[Value],
    households: &[Value],
    events: &[Value],
    plans: &[Value],
    budget: &[Value],
) -> Vec<Vec<String>> {
    let cell = |value: &Value, key: &str| -> String {
        match value.get(key) {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(number)) => number.to_string(),
            Some(Value::Bool(flag)) => flag.to_string(),
            _ => String::new(),
        }
    };
    match kind {
        "guests" => {
            let event_titles: HashMap<String, String> = events
                .iter()
                .filter_map(|event| {
                    Some((
                        s(event, "id")?.to_owned(),
                        s(event, "title").unwrap_or_default().to_owned(),
                    ))
                })
                .collect();
            let mut rows = vec![vec![
                "Tên hộ".into(),
                "Phía".into(),
                "Quan hệ".into(),
                "SĐT".into(),
                "Số người mời".into(),
                "Trẻ em".into(),
                "Ăn chay".into(),
                "Lễ được mời".into(),
                "Ghi chú".into(),
            ]];
            for household in households {
                let invited: Vec<String> = arr(household, "eventIds")
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|id| {
                        event_titles
                            .get(id)
                            .cloned()
                            .unwrap_or_else(|| id.to_owned())
                    })
                    .collect();
                rows.push(vec![
                    cell(household, "name"),
                    cell(household, "side"),
                    cell(household, "relation"),
                    cell(household, "phone"),
                    cell(household, "invitedCount"),
                    cell(household, "children"),
                    cell(household, "vegetarianCount"),
                    invited.join("; "),
                    cell(household, "notes"),
                ]);
            }
            rows
        }
        "seating" => {
            let household_names: HashMap<String, String> = households
                .iter()
                .filter_map(|household| {
                    Some((
                        s(household, "id")?.to_owned(),
                        s(household, "name").unwrap_or_default().to_owned(),
                    ))
                })
                .collect();
            let mut rows = vec![vec![
                "Kịch bản".into(),
                "Bàn".into(),
                "Sức chứa".into(),
                "Số người đã xếp".into(),
                "Khách".into(),
            ]];
            for plan in plans {
                for table in arr(plan, "tables") {
                    let names: Vec<String> = arr(table, "householdIds")
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|id| {
                            household_names
                                .get(id)
                                .cloned()
                                .unwrap_or_else(|| id.to_owned())
                        })
                        .collect();
                    rows.push(vec![
                        cell(plan, "name"),
                        cell(table, "name"),
                        cell(table, "capacity"),
                        cell(table, "seatedPeople"),
                        names.join("; "),
                    ]);
                }
            }
            rows
        }
        "budget" => {
            let mut rows = vec![vec![
                "Hạng mục".into(),
                "Tên khoản".into(),
                "Bên chi trả".into(),
                "Dự toán".into(),
                "Báo giá".into(),
                "Đã ký".into(),
                "Đã trả".into(),
                "Còn nợ".into(),
                "Hạn".into(),
            ]];
            for item in budget {
                rows.push(vec![
                    cell(item, "category"),
                    cell(item, "title"),
                    cell(item, "payer"),
                    cell(item, "estimated"),
                    cell(item, "quoted"),
                    cell(item, "signed"),
                    cell(item, "paid"),
                    cell(item, "owed"),
                    cell(item, "dueDate"),
                ]);
            }
            rows
        }
        _ => {
            let mut rows = vec![vec![
                "Việc".into(),
                "Nhóm".into(),
                "Hạn".into(),
                "Trạng thái".into(),
                "Người phụ trách".into(),
                "Ghi chú".into(),
            ]];
            for item in checklist {
                rows.push(vec![
                    cell(item, "title"),
                    cell(item, "category"),
                    cell(item, "dueDate"),
                    cell(item, "status"),
                    cell(item, "assigneeName"),
                    cell(item, "notes"),
                ]);
            }
            rows
        }
    }
}

async fn export_project(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((project_id, kind)): Path<(Uuid, String)>,
    Query(query): Query<ExportQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    if !matches!(kind.as_str(), "plan" | "guests" | "seating" | "budget") {
        return Err(ApiError::not_found());
    }
    match kind.as_str() {
        "budget" => access.require("budget", false)?,
        "guests" | "seating" => access.require("guests", false)?,
        _ => access.require("checklist", false)?,
    }
    let format = query.format.as_deref().unwrap_or("xlsx").to_owned();
    let checklist = list_payloads(&state, CHECKLIST, project_id).await?;
    let households = list_payloads(&state, HOUSEHOLDS, project_id).await?;
    let events = list_payloads(&state, EVENTS, project_id).await?;
    let plans: Vec<Value> = list_payloads(&state, TABLE_PLANS, project_id)
        .await?
        .into_iter()
        .map(|plan| table_plan_view(plan, &households))
        .collect();
    let budget = budget_items(&state, project_id).await?;
    let mut rows = export_rows(&kind, &checklist, &households, &events, &plans, &budget);
    let exported_at: DateTime<Utc> = Utc::now();
    rows.push(vec![format!(
        "Xuất lúc {} UTC bởi người dùng {}",
        exported_at.format("%Y-%m-%d %H:%M"),
        principal.user_id
    )]);
    let (bytes, content_type, extension) = match format.as_str() {
        "csv" => (
            planning_io::build_csv(&rows),
            "text/csv; charset=utf-8",
            "csv",
        ),
        "pdf" => (
            planning_io::build_pdf(
                &format!(
                    "Wedding Hub - {} - {}",
                    s(&access.project.payload, "title").unwrap_or_default(),
                    kind
                ),
                &rows,
            ),
            "application/pdf",
            "pdf",
        ),
        _ => (
            planning_io::build_xlsx("Wedding Hub", &rows)
                .map_err(|message| ApiError::internal("build xlsx export", &message))?,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "xlsx",
        ),
    };
    audit_project(
        &state,
        principal.user_id,
        "wedding_project.export",
        "export",
        project_id,
        project_id,
    )
    .await;
    let _ = headers;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"wedding-hub-{kind}.{extension}\""),
        )
        .body(axum::body::Body::from(bytes))
        .map_err(|error| ApiError::internal("export response", &error))
}

async fn data_export(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(project_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let access = load_access(&state, project_id, principal.user_id).await?;
    access.require_owner()?;
    let mut export = Map::new();
    export.insert("project".to_owned(), access.project_view());
    for (key, kind) in [
        ("events", EVENTS),
        ("members", MEMBERS),
        ("checklist", CHECKLIST),
        ("budget", BUDGET),
        ("guestHouseholds", HOUSEHOLDS),
        ("tablePlans", TABLE_PLANS),
        ("giftRecords", GIFTS),
        ("documents", DOCUMENTS),
        ("moodboard", MOODBOARD),
        ("vendorTrackings", VENDORS),
        ("wishes", WISHES),
        ("guestPhotos", PHOTOS),
        ("checkIns", CHECKINS),
    ] {
        export.insert(
            key.to_owned(),
            json!(list_payloads(&state, kind, project_id).await?),
        );
    }
    audit_project(
        &state,
        principal.user_id,
        "wedding_project.data_export",
        "wedding_project",
        project_id,
        project_id,
    )
    .await;
    Ok(ok(&request_id.0, Value::Object(export)))
}
