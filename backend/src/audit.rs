//! Append-only audit log (feature #11).
//!
//! `record` never fails the caller: a failed audit write is logged as a
//! warning so the business operation is not rolled back by bookkeeping.
//! PostgreSQL additionally enforces append-only with a trigger
//! (migration 0001) that rejects UPDATE/DELETE on `audit_logs`.

use crate::auth::AuthUser;
use crate::error::{ok, ApiResult};
use crate::models::AuditEntry;
use crate::rbac::Scope;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;

/// Record one audit entry. `details` must not contain secrets (passwords,
/// tokens); callers pass ids and non-sensitive context only.
pub async fn record(
    state: &AppState,
    organization_id: Option<Uuid>,
    actor: Option<Uuid>,
    action: &str,
    resource_type: &str,
    resource_id: Option<String>,
    details: serde_json::Value,
) {
    let entry = AuditEntry {
        id: Uuid::new_v4(),
        organization_id,
        actor_user_id: actor,
        action: action.to_owned(),
        resource_type: resource_type.to_owned(),
        resource_id,
        details,
        created_at: Utc::now(),
    };
    if let Err(error) = state.store.create_audit_entry(entry).await {
        tracing::warn!(
            %error,
            action,
            resource_type,
            "failed to write audit entry"
        );
    }
}

pub fn request_id(headers: &HeaderMap) -> String {
    headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
        .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned)
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    limit: Option<i64>,
}

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/organizations/{id}/audit-logs",
        get(list_audit_logs),
    )
}

async fn list_audit_logs(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(organization_id): Path<Uuid>,
    Query(query): Query<ListQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    principal.require("audit_log:read", Scope::Organization(organization_id))?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let entries = state
        .store
        .audit_entries_of_org(organization_id, limit)
        .await?;
    Ok(ok(&request_id(&headers), entries))
}
