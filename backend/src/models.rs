//! Domain records shared by the in-memory and PostgreSQL stores.
//! Tenant-owned records always carry `organization_id` (feature #2).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: Uuid,
    pub email: Option<String>,
    pub phone: Option<String>,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub display_name: String,
    pub email_verified_at: Option<DateTime<Utc>>,
    pub phone_verified_at: Option<DateTime<Utc>>,
    /// `PLATFORM_ADMIN` / `PLATFORM_SUPPORT` when the account is platform staff.
    pub platform_role: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub device_label: String,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub replaced_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct OneTimeToken {
    pub id: Uuid,
    pub user_id: Uuid,
    /// `email_verify` | `phone_verify` | `password_reset`
    pub purpose: String,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    /// studio | venue | makeup | planner | other (free-form vendor kind)
    pub kind: String,
    pub status: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Branch {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub address: Option<String>,
    pub province_code: Option<String>,
    pub phone: Option<String>,
    pub is_primary: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Membership {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub user_id: Uuid,
    /// `VENDOR_OWNER` | `VENDOR_MANAGER` | `VENDOR_STAFF` | FREELANCER
    pub role: String,
    pub branch_id: Option<Uuid>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceCategory {
    pub code: String,
    pub name_vi: String,
    pub parent_code: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Province {
    pub code: String,
    pub name_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct District {
    pub code: String,
    pub province_code: String,
    pub name_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaAsset {
    pub id: Uuid,
    pub organization_id: Option<Uuid>,
    pub owner_user_id: Uuid,
    pub storage_key: String,
    pub original_filename: String,
    pub content_type: String,
    pub size_bytes: i64,
    /// pending | ready | rejected
    pub status: String,
    /// private | public
    pub visibility: String,
    /// Image variant metadata: [{kind, width, height, storageKey}, ...]
    pub variants: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization_id: Option<Uuid>,
    /// `in_app` | email
    pub channel: String,
    pub event_type: String,
    pub title: String,
    pub body: String,
    /// queued | sent | failed | read
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub sent_at: Option<DateTime<Utc>>,
    /// Email outbox delivery attempts made so far (migration 0007).
    #[serde(default)]
    pub attempts: i32,
    /// Earliest time the next email delivery attempt is due; `None` = due now.
    #[serde(default)]
    pub next_attempt_at: Option<DateTime<Utc>>,
    /// Last delivery error (single line, truncated); `None` after success.
    #[serde(default)]
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub id: Uuid,
    pub organization_id: Option<Uuid>,
    pub actor_user_id: Option<Uuid>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub details: Value,
    pub created_at: DateTime<Utc>,
}

/// One GĐ1 planning aggregate row (features #15-#34). `kind` selects the
/// table (`wedding_events`, `guest_households`, ...); `project_id` is the
/// isolation scope and `payload` is the aggregate document.
#[derive(Debug, Clone)]
pub struct PlanningEntity {
    pub kind: String,
    pub id: Uuid,
    pub project_id: Uuid,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One GĐ2 marketplace aggregate row (features #35-#52), following the same
/// JSONB-document pattern as [`PlanningEntity`]. `kind` selects the table
/// (`vendor_profiles`, `vendor_leads`, ...); `scope_id` is the isolation
/// key for the kind (organization, wedding project, user, thread, ...) and
/// is `None` only for platform-wide rows (guides, platform coupons,
/// reports). Handlers must re-check scope before exposing anything.
#[derive(Debug, Clone)]
pub struct MarketplaceEntity {
    pub kind: String,
    pub id: Uuid,
    pub scope_id: Option<Uuid>,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Registry row proving a booking really completed (feature #42). GĐ3
/// booking completion will populate this; until then only tests and future
/// booking code write it through `Store::record_booking_completion`.
/// A review is eligible only when a row exists for the booking and the
/// reviewing couple.
#[derive(Debug, Clone)]
pub struct BookingCompletion {
    pub booking_id: Uuid,
    pub wedding_project_id: Option<Uuid>,
    pub couple_user_id: Uuid,
    pub organization_id: Uuid,
    pub completed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecklistTemplate {
    pub code: String,
    pub name_vi: String,
    pub region: Option<String>,
    pub items: Value,
}
