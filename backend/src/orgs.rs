//! Organizations, branches, memberships and public taxonomy
//! (features #7, #8). Every tenant-owned lookup is filtered by
//! `organization_id`; cross-tenant ids answer `NOT_A_MEMBER` / `NOT_FOUND`
//! instead of leaking another tenant's data.

use crate::audit;
use crate::auth::AuthUser;
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::{Branch, Membership, Organization};
use crate::notifications;
use crate::rbac::{
    Principal, Scope, ROLE_FREELANCER, ROLE_VENDOR_MANAGER, ROLE_VENDOR_OWNER, ROLE_VENDOR_STAFF,
};
use crate::routes::RequestId;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/organizations", post(create_organization))
        .route(
            "/api/v1/organizations/{id}",
            get(get_organization).patch(patch_organization),
        )
        .route(
            "/api/v1/organizations/{id}/branches",
            get(list_branches).post(create_branch),
        )
        .route(
            "/api/v1/organizations/{id}/branches/{branch_id}",
            patch(patch_branch),
        )
        .route("/api/v1/organizations/{id}/members", get(list_members))
        .route(
            "/api/v1/organizations/{id}/members/invite",
            post(invite_member),
        )
        .route(
            "/api/v1/organizations/{id}/members/{membership_id}",
            patch(patch_member).delete(delete_member),
        )
        .route("/api/v1/service-categories", get(service_categories))
        .route("/api/v1/provinces", get(provinces))
        .route(
            "/api/v1/provinces/{code}/districts",
            get(districts_of_province),
        )
        .route("/api/v1/checklist-templates", get(checklist_templates))
}

const INVITABLE_ROLES: &[&str] = &[
    ROLE_VENDOR_OWNER,
    ROLE_VENDOR_MANAGER,
    ROLE_VENDOR_STAFF,
    ROLE_FREELANCER,
];

pub(crate) fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in name.to_lowercase().chars() {
        let mapped = match ch {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'đ' => 'd',
            other => other.to_ascii_lowercase(),
        };
        if mapped.is_ascii_alphanumeric() {
            slug.push(mapped);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_owned();
    if slug.is_empty() {
        "to-chuc".to_owned()
    } else {
        slug
    }
}

fn require_owner(principal: &Principal, organization_id: Uuid) -> ApiResult<()> {
    match principal.role_in_org(organization_id) {
        Some(ROLE_VENDOR_OWNER) => Ok(()),
        Some(_) => Err(ApiError::forbidden()),
        None if principal.platform_role.is_some() => Err(ApiError::forbidden()),
        None => Err(ApiError::not_a_member()),
    }
}

async fn ensure_not_last_owner(
    state: &AppState,
    organization_id: Uuid,
    target: &Membership,
) -> ApiResult<()> {
    if target.role != ROLE_VENDOR_OWNER || target.status != "active" {
        return Ok(());
    }
    let owners = state
        .store
        .memberships_of_org(organization_id)
        .await?
        .into_iter()
        .filter(|m| m.role == ROLE_VENDOR_OWNER && m.status == "active")
        .count();
    if owners <= 1 {
        Err(ApiError::conflict(
            "LAST_OWNER",
            "Tổ chức cần ít nhất một chủ sở hữu, không thể hạ quyền hoặc xoá chủ sở hữu cuối cùng.",
        ))
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Organizations
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateOrganizationRequest {
    name: String,
    kind: Option<String>,
    branch_name: Option<String>,
}

async fn create_organization(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<CreateOrganizationRequest>,
) -> ApiResult<Response> {
    let name = body.name.trim().to_owned();
    if name.is_empty() {
        return Err(ApiError::validation(
            "name",
            "REQUIRED",
            "Vui lòng nhập tên tổ chức.",
        ));
    }
    let kind = body
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("other")
        .to_owned();
    let org_id = Uuid::new_v4();
    let organization = state
        .store
        .create_organization(Organization {
            id: org_id,
            slug: format!("{}-{}", slugify(&name), &org_id.simple().to_string()[..8]),
            name,
            kind,
            status: "active".to_owned(),
            created_by: principal.user_id,
            created_at: Utc::now(),
        })
        .await?;

    let branch_name = body
        .branch_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Chi nhánh chính")
        .to_owned();
    let branch = state
        .store
        .create_branch(Branch {
            id: Uuid::new_v4(),
            organization_id: organization.id,
            name: branch_name,
            address: None,
            province_code: None,
            phone: None,
            is_primary: true,
            created_at: Utc::now(),
        })
        .await?;

    let membership = state
        .store
        .create_membership(Membership {
            id: Uuid::new_v4(),
            organization_id: organization.id,
            user_id: principal.user_id,
            role: ROLE_VENDOR_OWNER.to_owned(),
            branch_id: Some(branch.id),
            status: "active".to_owned(),
            created_at: Utc::now(),
        })
        .await?;

    audit::record(
        &state,
        Some(organization.id),
        Some(principal.user_id),
        "organization.create",
        "organization",
        Some(organization.id.to_string()),
        json!({ "name": organization.name, "kind": organization.kind }),
    )
    .await;

    Ok(created(
        &request_id.0,
        json!({
            "organization": organization,
            "branch": branch,
            "membership": membership,
        }),
    ))
}

async fn get_organization(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    principal.require("organization:read", Scope::Organization(organization_id))?;
    let organization = state
        .store
        .organization_by_id(organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(ok(&request_id.0, json!({ "organization": organization })))
}

#[derive(Debug, Deserialize)]
struct PatchOrganizationRequest {
    name: Option<String>,
    kind: Option<String>,
    status: Option<String>,
}

async fn patch_organization(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<PatchOrganizationRequest>,
) -> ApiResult<Response> {
    principal.require("organization:update", Scope::Organization(organization_id))?;
    let mut organization = state
        .store
        .organization_by_id(organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if let Some(name) = body.name {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return Err(ApiError::validation(
                "name",
                "REQUIRED",
                "Vui lòng nhập tên tổ chức.",
            ));
        }
        organization.name = name;
    }
    if let Some(kind) = body.kind {
        let kind = kind.trim().to_owned();
        if kind.is_empty() {
            return Err(ApiError::validation(
                "kind",
                "REQUIRED",
                "Vui lòng chọn loại hình tổ chức.",
            ));
        }
        organization.kind = kind;
    }
    if let Some(status) = body.status {
        if !matches!(status.as_str(), "active" | "inactive" | "suspended") {
            return Err(ApiError::validation(
                "status",
                "STATUS_INVALID",
                "Trạng thái tổ chức chưa hợp lệ.",
            ));
        }
        organization.status = status;
    }
    state.store.update_organization(&organization).await?;
    audit::record(
        &state,
        Some(organization_id),
        Some(principal.user_id),
        "organization.update",
        "organization",
        Some(organization_id.to_string()),
        json!({ "name": organization.name, "kind": organization.kind, "status": organization.status }),
    )
    .await;
    Ok(ok(&request_id.0, json!({ "organization": organization })))
}

// ---------------------------------------------------------------------------
// Branches
// ---------------------------------------------------------------------------

async fn list_branches(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    principal.require("branch:read", Scope::Organization(organization_id))?;
    let branches = state.store.branches_of_org(organization_id).await?;
    Ok(ok(&request_id.0, json!({ "branches": branches })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BranchRequest {
    name: Option<String>,
    address: Option<String>,
    province_code: Option<String>,
    phone: Option<String>,
    is_primary: Option<bool>,
}

async fn create_branch(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<BranchRequest>,
) -> ApiResult<Response> {
    principal.require("branch:manage", Scope::Organization(organization_id))?;
    crate::growth::ensure_plan_capacity(&state, organization_id, "branches").await?;
    let name = body
        .name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ApiError::validation("name", "REQUIRED", "Vui lòng nhập tên chi nhánh."))?
        .to_owned();
    let branch = state
        .store
        .create_branch(Branch {
            id: Uuid::new_v4(),
            organization_id,
            name,
            address: body.address,
            province_code: body.province_code,
            phone: body.phone,
            is_primary: body.is_primary.unwrap_or(false),
            created_at: Utc::now(),
        })
        .await?;
    audit::record(
        &state,
        Some(organization_id),
        Some(principal.user_id),
        "branch.create",
        "branch",
        Some(branch.id.to_string()),
        json!({ "name": branch.name }),
    )
    .await;
    Ok(created(&request_id.0, json!({ "branch": branch })))
}

async fn patch_branch(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, branch_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<BranchRequest>,
) -> ApiResult<Response> {
    principal.require("branch:manage", Scope::Organization(organization_id))?;
    crate::growth::ensure_plan_capacity(&state, organization_id, "branches").await?;
    // Tenant-filtered lookup: a branch of another organization is a 404.
    let mut branch = state
        .store
        .branch_in_org(organization_id, branch_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if let Some(name) = body.name {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return Err(ApiError::validation(
                "name",
                "REQUIRED",
                "Vui lòng nhập tên chi nhánh.",
            ));
        }
        branch.name = name;
    }
    if body.address.is_some() {
        branch.address = body.address;
    }
    if body.province_code.is_some() {
        branch.province_code = body.province_code;
    }
    if body.phone.is_some() {
        branch.phone = body.phone;
    }
    if let Some(is_primary) = body.is_primary {
        branch.is_primary = is_primary;
    }
    state.store.update_branch(&branch).await?;
    audit::record(
        &state,
        Some(organization_id),
        Some(principal.user_id),
        "branch.update",
        "branch",
        Some(branch.id.to_string()),
        json!({ "name": branch.name }),
    )
    .await;
    Ok(ok(&request_id.0, json!({ "branch": branch })))
}

// ---------------------------------------------------------------------------
// Members
// ---------------------------------------------------------------------------

async fn list_members(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
) -> ApiResult<Response> {
    principal.require("membership:read", Scope::Organization(organization_id))?;
    let memberships = state.store.memberships_of_org(organization_id).await?;
    let mut members = Vec::with_capacity(memberships.len());
    for membership in memberships {
        let user = state.store.user_by_id(membership.user_id).await?;
        members.push(json!({
            "id": membership.id,
            "organizationId": membership.organization_id,
            "userId": membership.user_id,
            "role": membership.role,
            "branchId": membership.branch_id,
            "status": membership.status,
            "createdAt": membership.created_at,
            "displayName": user.as_ref().map(|u| u.display_name.clone()),
            "email": user.as_ref().and_then(|u| u.email.clone()),
            "phone": user.as_ref().and_then(|u| u.phone.clone()),
        }));
    }
    Ok(ok(&request_id.0, json!({ "members": members })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InviteMemberRequest {
    email: Option<String>,
    phone: Option<String>,
    role: String,
    branch_id: Option<Uuid>,
}

async fn invite_member(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(organization_id): Path<Uuid>,
    Json(body): Json<InviteMemberRequest>,
) -> ApiResult<Response> {
    principal.require("membership:invite", Scope::Organization(organization_id))?;
    if !INVITABLE_ROLES.contains(&body.role.as_str()) {
        return Err(ApiError::validation(
            "role",
            "ROLE_INVALID",
            "Vai trò thành viên chưa hợp lệ.",
        ));
    }
    let organization = state
        .store
        .organization_by_id(organization_id)
        .await?
        .ok_or_else(ApiError::not_found)?;

    let invited = match (&body.email, &body.phone) {
        (Some(email), _) => {
            state
                .store
                .user_by_email(&email.trim().to_lowercase())
                .await?
        }
        (None, Some(phone)) => {
            let phone: String = phone
                .chars()
                .filter(|c| !matches!(c, ' ' | '.' | '-' | '(' | ')'))
                .collect();
            state.store.user_by_phone(&phone).await?
        }
        (None, None) => {
            return Err(ApiError::validation(
                "email",
                "IDENTIFIER_REQUIRED",
                "Cần email hoặc số điện thoại của người được mời.",
            ));
        }
    };
    // GĐ0 invites only existing accounts; email-invite for strangers is a
    // later feature, so this is a plain NOT_FOUND with guidance.
    let invited = invited.ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Chưa có tài khoản với email/số điện thoại này. Hãy nhờ họ đăng ký trước rồi mời lại.",
        )
    })?;

    if let Some(branch_id) = body.branch_id {
        state
            .store
            .branch_in_org(organization_id, branch_id)
            .await?
            .ok_or_else(ApiError::not_found)?;
    }

    let membership = state
        .store
        .create_membership(Membership {
            id: Uuid::new_v4(),
            organization_id,
            user_id: invited.id,
            role: body.role.clone(),
            branch_id: body.branch_id,
            status: "active".to_owned(),
            created_at: Utc::now(),
        })
        .await?;

    audit::record(
        &state,
        Some(organization_id),
        Some(principal.user_id),
        "membership.invite",
        "membership",
        Some(membership.id.to_string()),
        json!({ "userId": invited.id, "role": body.role }),
    )
    .await;
    let vars: [(&str, &str); 3] = [
        ("name", &invited.display_name),
        ("organizationName", &organization.name),
        ("role", &body.role),
    ];
    if let Err(error) = notifications::notify(
        &state,
        invited.id,
        Some(organization_id),
        "member_invited",
        &vars,
    )
    .await
    {
        tracing::warn!(%error, "failed to notify invited member");
    }

    Ok(created(&request_id.0, json!({ "membership": membership })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PatchMemberRequest {
    role: Option<String>,
    status: Option<String>,
    branch_id: Option<Uuid>,
}

async fn patch_member(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, membership_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<PatchMemberRequest>,
) -> ApiResult<Response> {
    require_owner(&principal, organization_id)?;
    let mut membership = state
        .store
        .membership_in_org(organization_id, membership_id)
        .await?
        .ok_or_else(ApiError::not_found)?;

    let demotes_owner = body
        .role
        .as_deref()
        .is_some_and(|role| role != ROLE_VENDOR_OWNER)
        || body
            .status
            .as_deref()
            .is_some_and(|status| status != "active");
    if demotes_owner {
        ensure_not_last_owner(&state, organization_id, &membership).await?;
    }
    if let Some(role) = &body.role {
        if !INVITABLE_ROLES.contains(&role.as_str()) {
            return Err(ApiError::validation(
                "role",
                "ROLE_INVALID",
                "Vai trò thành viên chưa hợp lệ.",
            ));
        }
        membership.role.clone_from(role);
    }
    if let Some(status) = &body.status {
        if !matches!(status.as_str(), "active" | "inactive" | "suspended") {
            return Err(ApiError::validation(
                "status",
                "STATUS_INVALID",
                "Trạng thái thành viên chưa hợp lệ.",
            ));
        }
        membership.status.clone_from(status);
    }
    if let Some(branch_id) = body.branch_id {
        state
            .store
            .branch_in_org(organization_id, branch_id)
            .await?
            .ok_or_else(ApiError::not_found)?;
        membership.branch_id = Some(branch_id);
    }
    state.store.update_membership(&membership).await?;
    audit::record(
        &state,
        Some(organization_id),
        Some(principal.user_id),
        "membership.update",
        "membership",
        Some(membership.id.to_string()),
        json!({ "userId": membership.user_id, "role": membership.role, "status": membership.status }),
    )
    .await;
    Ok(ok(&request_id.0, json!({ "membership": membership })))
}

async fn delete_member(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path((organization_id, membership_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    require_owner(&principal, organization_id)?;
    let membership = state
        .store
        .membership_in_org(organization_id, membership_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    ensure_not_last_owner(&state, organization_id, &membership).await?;
    state
        .store
        .delete_membership(organization_id, membership_id)
        .await?;
    audit::record(
        &state,
        Some(organization_id),
        Some(principal.user_id),
        "membership.delete",
        "membership",
        Some(membership_id.to_string()),
        json!({ "userId": membership.user_id, "role": membership.role }),
    )
    .await;
    Ok(ok(&request_id.0, json!({ "deleted": true })))
}

// ---------------------------------------------------------------------------
// Public taxonomy (feature #8)
// ---------------------------------------------------------------------------

async fn service_categories(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let categories = state.store.service_categories().await?;
    Ok(ok(
        &request_id.0,
        json!({ "serviceCategories": categories }),
    ))
}

async fn provinces(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let provinces = state.store.provinces().await?;
    Ok(ok(&request_id.0, json!({ "provinces": provinces })))
}

async fn districts_of_province(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(code): Path<String>,
) -> ApiResult<Response> {
    let districts = state.store.districts_of_province(&code).await?;
    Ok(ok(&request_id.0, json!({ "districts": districts })))
}

async fn checklist_templates(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let templates = state.store.checklist_templates().await?;
    Ok(ok(
        &request_id.0,
        json!({ "checklistTemplates": templates }),
    ))
}
