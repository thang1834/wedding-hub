//! Storage abstraction (feature #2). Two implementations share one trait:
//! `MemoryStore` for development/tests without PostgreSQL (data is lost on
//! restart and healthcheck reports `store: "memory"`), and `PgStore`
//! (src/pg.rs) used whenever `DATABASE_URL` is set. Tenant-owned queries
//! always filter by `organization_id`.

use crate::error::{ApiError, ApiResult};
use crate::models::{
    AuditEntry, BookingCompletion, Branch, ChecklistTemplate, District, MarketplaceEntity,
    MediaAsset, Membership, Notification, OneTimeToken, Organization, PlanningEntity, Province,
    RefreshToken, ServiceCategory, User,
};
use crate::seed_data;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[async_trait]
pub trait Store: Send + Sync {
    fn kind(&self) -> &'static str;

    // Users & tokens
    async fn create_user(&self, user: User) -> ApiResult<User>;
    async fn user_by_id(&self, id: Uuid) -> ApiResult<Option<User>>;
    async fn user_by_email(&self, email: &str) -> ApiResult<Option<User>>;
    async fn user_by_phone(&self, phone: &str) -> ApiResult<Option<User>>;
    async fn update_user(&self, user: &User) -> ApiResult<()>;
    async fn create_refresh_token(&self, token: RefreshToken) -> ApiResult<()>;
    async fn refresh_token_by_hash(&self, hash: &str) -> ApiResult<Option<RefreshToken>>;
    async fn update_refresh_token(&self, token: &RefreshToken) -> ApiResult<()>;
    async fn refresh_tokens_for_user(&self, user_id: Uuid) -> ApiResult<Vec<RefreshToken>>;
    async fn revoke_all_refresh_tokens(&self, user_id: Uuid) -> ApiResult<()>;
    async fn create_one_time_token(&self, token: OneTimeToken) -> ApiResult<()>;
    async fn one_time_token_by_hash(
        &self,
        purpose: &str,
        hash: &str,
    ) -> ApiResult<Option<OneTimeToken>>;
    async fn update_one_time_token(&self, token: &OneTimeToken) -> ApiResult<()>;

    // Organizations / branches / memberships (tenant-filtered)
    async fn create_organization(&self, org: Organization) -> ApiResult<Organization>;
    async fn organization_by_id(&self, id: Uuid) -> ApiResult<Option<Organization>>;
    async fn update_organization(&self, org: &Organization) -> ApiResult<()>;
    async fn create_branch(&self, branch: Branch) -> ApiResult<Branch>;
    async fn branches_of_org(&self, organization_id: Uuid) -> ApiResult<Vec<Branch>>;
    async fn branch_in_org(
        &self,
        organization_id: Uuid,
        branch_id: Uuid,
    ) -> ApiResult<Option<Branch>>;
    async fn update_branch(&self, branch: &Branch) -> ApiResult<()>;
    async fn create_membership(&self, membership: Membership) -> ApiResult<Membership>;
    async fn memberships_of_org(&self, organization_id: Uuid) -> ApiResult<Vec<Membership>>;
    async fn memberships_of_user(&self, user_id: Uuid) -> ApiResult<Vec<Membership>>;
    async fn membership_in_org(
        &self,
        organization_id: Uuid,
        membership_id: Uuid,
    ) -> ApiResult<Option<Membership>>;
    async fn update_membership(&self, membership: &Membership) -> ApiResult<()>;
    async fn delete_membership(&self, organization_id: Uuid, membership_id: Uuid) -> ApiResult<()>;

    // Taxonomy / reference data
    async fn service_categories(&self) -> ApiResult<Vec<ServiceCategory>>;
    async fn provinces(&self) -> ApiResult<Vec<Province>>;
    async fn districts_of_province(&self, province_code: &str) -> ApiResult<Vec<District>>;
    async fn checklist_templates(&self) -> ApiResult<Vec<ChecklistTemplate>>;

    // Media
    async fn create_media(&self, asset: MediaAsset) -> ApiResult<MediaAsset>;
    async fn media_by_id(&self, id: Uuid) -> ApiResult<Option<MediaAsset>>;
    async fn update_media(&self, asset: &MediaAsset) -> ApiResult<()>;

    // Notifications & audit
    async fn create_notification(&self, notification: Notification) -> ApiResult<Notification>;
    async fn notifications_of_user(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> ApiResult<Vec<Notification>>;
    /// Queued email rows that are due now (`next_attempt_at` null or past).
    async fn queued_email_notifications(&self, limit: i64) -> ApiResult<Vec<Notification>>;
    async fn update_notification(&self, notification: &Notification) -> ApiResult<()>;
    async fn create_audit_entry(&self, entry: AuditEntry) -> ApiResult<()>;
    async fn audit_entries_of_org(
        &self,
        organization_id: Uuid,
        limit: i64,
    ) -> ApiResult<Vec<AuditEntry>>;

    // GĐ1 planning aggregates (features #15-#34), scoped by project.
    async fn put_planning_entity(&self, entity: PlanningEntity) -> ApiResult<PlanningEntity>;
    async fn planning_entity(&self, kind: &str, id: Uuid) -> ApiResult<Option<PlanningEntity>>;
    async fn planning_entities(
        &self,
        kind: &str,
        project_id: Uuid,
    ) -> ApiResult<Vec<PlanningEntity>>;
    /// Cross-project lookup for public slug/token/member resolution only;
    /// callers must re-check scope before exposing anything.
    async fn planning_entities_all(&self, kind: &str) -> ApiResult<Vec<PlanningEntity>>;
    async fn delete_planning_entity(&self, kind: &str, id: Uuid) -> ApiResult<()>;

    // GĐ2 marketplace aggregates (features #35-#52). `scope_id` is the
    // isolation key per kind (organization / project / user / thread);
    // cross-scope listing is for public catalogue + admin queues only and
    // callers must re-check scope before exposing anything.
    async fn put_marketplace_entity(
        &self,
        entity: MarketplaceEntity,
    ) -> ApiResult<MarketplaceEntity>;
    async fn marketplace_entity(
        &self,
        kind: &str,
        id: Uuid,
    ) -> ApiResult<Option<MarketplaceEntity>>;
    async fn marketplace_entities(&self, kind: &str) -> ApiResult<Vec<MarketplaceEntity>>;
    async fn delete_marketplace_entity(&self, kind: &str, id: Uuid) -> ApiResult<()>;
    /// Record that a booking completed so the couple may review the vendor
    /// (feature #42). GĐ3 booking completion is the production caller.
    async fn record_booking_completion(&self, completion: BookingCompletion) -> ApiResult<()>;

    // GĐ3 atomic anti-double-booking (feature #55). The entity is a
    // `resource_reservations` row whose payload carries resourceId /
    // startsAt / endsAt (buffered interval) / status. Returns Ok(false)
    // when an active reservation for the same resource overlaps the
    // buffered interval; the check and the insert are one atomic step
    // (single write lock in memory, advisory lock + exclusion constraint
    // in PostgreSQL), so concurrent holds cannot both win.
    async fn create_reservation_if_free(
        &self,
        entity: MarketplaceEntity,
        resource_id: Uuid,
        buffered_start: chrono::DateTime<chrono::Utc>,
        buffered_end: chrono::DateTime<chrono::Utc>,
    ) -> ApiResult<bool>;
    /// Release a reservation: payload status becomes `released` and, in
    /// PostgreSQL, its exclusion-range row is deleted in the same
    /// transaction. Releasing an unknown/already-released id is a no-op.
    async fn release_reservation(&self, reservation_id: Uuid) -> ApiResult<()>;
}

pub type SharedStore = Arc<dyn Store>;

#[derive(Default)]
struct MemoryData {
    users: HashMap<Uuid, User>,
    refresh_tokens: HashMap<Uuid, RefreshToken>,
    one_time_tokens: HashMap<Uuid, OneTimeToken>,
    organizations: HashMap<Uuid, Organization>,
    branches: HashMap<Uuid, Branch>,
    memberships: HashMap<Uuid, Membership>,
    media: HashMap<Uuid, MediaAsset>,
    notifications: HashMap<Uuid, Notification>,
    audit: Vec<AuditEntry>,
    planning: HashMap<(String, Uuid), PlanningEntity>,
    marketplace: HashMap<(String, Uuid), MarketplaceEntity>,
}

pub struct MemoryStore {
    data: RwLock<MemoryData>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            data: RwLock::new(MemoryData::default()),
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Store for MemoryStore {
    fn kind(&self) -> &'static str {
        "memory"
    }

    async fn create_user(&self, user: User) -> ApiResult<User> {
        let mut data = self.data.write().await;
        if let Some(email) = &user.email {
            if data.users.values().any(|u| u.email.as_ref() == Some(email)) {
                return Err(ApiError::conflict(
                    "EMAIL_TAKEN",
                    "Email này đã được đăng ký.",
                ));
            }
        }
        if let Some(phone) = &user.phone {
            if data.users.values().any(|u| u.phone.as_ref() == Some(phone)) {
                return Err(ApiError::conflict(
                    "PHONE_TAKEN",
                    "Số điện thoại này đã được đăng ký.",
                ));
            }
        }
        data.users.insert(user.id, user.clone());
        Ok(user)
    }

    async fn user_by_id(&self, id: Uuid) -> ApiResult<Option<User>> {
        Ok(self.data.read().await.users.get(&id).cloned())
    }

    async fn user_by_email(&self, email: &str) -> ApiResult<Option<User>> {
        Ok(self
            .data
            .read()
            .await
            .users
            .values()
            .find(|u| u.email.as_deref() == Some(email))
            .cloned())
    }

    async fn user_by_phone(&self, phone: &str) -> ApiResult<Option<User>> {
        Ok(self
            .data
            .read()
            .await
            .users
            .values()
            .find(|u| u.phone.as_deref() == Some(phone))
            .cloned())
    }

    async fn update_user(&self, user: &User) -> ApiResult<()> {
        self.data.write().await.users.insert(user.id, user.clone());
        Ok(())
    }

    async fn create_refresh_token(&self, token: RefreshToken) -> ApiResult<()> {
        self.data
            .write()
            .await
            .refresh_tokens
            .insert(token.id, token);
        Ok(())
    }

    async fn refresh_token_by_hash(&self, hash: &str) -> ApiResult<Option<RefreshToken>> {
        Ok(self
            .data
            .read()
            .await
            .refresh_tokens
            .values()
            .find(|t| t.token_hash == hash)
            .cloned())
    }

    async fn update_refresh_token(&self, token: &RefreshToken) -> ApiResult<()> {
        self.data
            .write()
            .await
            .refresh_tokens
            .insert(token.id, token.clone());
        Ok(())
    }

    async fn refresh_tokens_for_user(&self, user_id: Uuid) -> ApiResult<Vec<RefreshToken>> {
        let mut tokens: Vec<_> = self
            .data
            .read()
            .await
            .refresh_tokens
            .values()
            .filter(|t| t.user_id == user_id)
            .cloned()
            .collect();
        tokens.sort_by_key(|t| std::cmp::Reverse(t.created_at));
        Ok(tokens)
    }

    async fn revoke_all_refresh_tokens(&self, user_id: Uuid) -> ApiResult<()> {
        let now = chrono::Utc::now();
        for token in self.data.write().await.refresh_tokens.values_mut() {
            if token.user_id == user_id && token.revoked_at.is_none() {
                token.revoked_at = Some(now);
            }
        }
        Ok(())
    }

    async fn create_one_time_token(&self, token: OneTimeToken) -> ApiResult<()> {
        self.data
            .write()
            .await
            .one_time_tokens
            .insert(token.id, token);
        Ok(())
    }

    async fn one_time_token_by_hash(
        &self,
        purpose: &str,
        hash: &str,
    ) -> ApiResult<Option<OneTimeToken>> {
        Ok(self
            .data
            .read()
            .await
            .one_time_tokens
            .values()
            .find(|t| t.purpose == purpose && t.token_hash == hash)
            .cloned())
    }

    async fn update_one_time_token(&self, token: &OneTimeToken) -> ApiResult<()> {
        self.data
            .write()
            .await
            .one_time_tokens
            .insert(token.id, token.clone());
        Ok(())
    }

    async fn create_organization(&self, org: Organization) -> ApiResult<Organization> {
        self.data
            .write()
            .await
            .organizations
            .insert(org.id, org.clone());
        Ok(org)
    }

    async fn organization_by_id(&self, id: Uuid) -> ApiResult<Option<Organization>> {
        Ok(self.data.read().await.organizations.get(&id).cloned())
    }

    async fn update_organization(&self, org: &Organization) -> ApiResult<()> {
        self.data
            .write()
            .await
            .organizations
            .insert(org.id, org.clone());
        Ok(())
    }

    async fn create_branch(&self, branch: Branch) -> ApiResult<Branch> {
        self.data
            .write()
            .await
            .branches
            .insert(branch.id, branch.clone());
        Ok(branch)
    }

    async fn branches_of_org(&self, organization_id: Uuid) -> ApiResult<Vec<Branch>> {
        Ok(self
            .data
            .read()
            .await
            .branches
            .values()
            .filter(|b| b.organization_id == organization_id)
            .cloned()
            .collect())
    }

    async fn branch_in_org(
        &self,
        organization_id: Uuid,
        branch_id: Uuid,
    ) -> ApiResult<Option<Branch>> {
        Ok(self
            .data
            .read()
            .await
            .branches
            .get(&branch_id)
            .filter(|b| b.organization_id == organization_id)
            .cloned())
    }

    async fn update_branch(&self, branch: &Branch) -> ApiResult<()> {
        self.data
            .write()
            .await
            .branches
            .insert(branch.id, branch.clone());
        Ok(())
    }

    async fn create_membership(&self, membership: Membership) -> ApiResult<Membership> {
        let mut data = self.data.write().await;
        if data.memberships.values().any(|m| {
            m.organization_id == membership.organization_id
                && m.user_id == membership.user_id
                && m.status == "active"
        }) {
            return Err(ApiError::conflict(
                "MEMBERSHIP_EXISTS",
                "Người này đã là thành viên của tổ chức.",
            ));
        }
        data.memberships.insert(membership.id, membership.clone());
        Ok(membership)
    }

    async fn memberships_of_org(&self, organization_id: Uuid) -> ApiResult<Vec<Membership>> {
        Ok(self
            .data
            .read()
            .await
            .memberships
            .values()
            .filter(|m| m.organization_id == organization_id)
            .cloned()
            .collect())
    }

    async fn memberships_of_user(&self, user_id: Uuid) -> ApiResult<Vec<Membership>> {
        Ok(self
            .data
            .read()
            .await
            .memberships
            .values()
            .filter(|m| m.user_id == user_id && m.status == "active")
            .cloned()
            .collect())
    }

    async fn membership_in_org(
        &self,
        organization_id: Uuid,
        membership_id: Uuid,
    ) -> ApiResult<Option<Membership>> {
        Ok(self
            .data
            .read()
            .await
            .memberships
            .get(&membership_id)
            .filter(|m| m.organization_id == organization_id)
            .cloned())
    }

    async fn update_membership(&self, membership: &Membership) -> ApiResult<()> {
        self.data
            .write()
            .await
            .memberships
            .insert(membership.id, membership.clone());
        Ok(())
    }

    async fn delete_membership(&self, organization_id: Uuid, membership_id: Uuid) -> ApiResult<()> {
        let mut data = self.data.write().await;
        match data.memberships.get(&membership_id) {
            Some(m) if m.organization_id == organization_id => {
                data.memberships.remove(&membership_id);
                Ok(())
            }
            _ => Err(ApiError::not_found()),
        }
    }

    async fn service_categories(&self) -> ApiResult<Vec<ServiceCategory>> {
        Ok(seed_data::service_categories())
    }

    async fn provinces(&self) -> ApiResult<Vec<Province>> {
        Ok(seed_data::provinces())
    }

    async fn districts_of_province(&self, province_code: &str) -> ApiResult<Vec<District>> {
        Ok(seed_data::districts()
            .into_iter()
            .filter(|d| d.province_code == province_code)
            .collect())
    }

    async fn checklist_templates(&self) -> ApiResult<Vec<ChecklistTemplate>> {
        Ok(seed_data::checklist_templates())
    }

    async fn create_media(&self, asset: MediaAsset) -> ApiResult<MediaAsset> {
        self.data
            .write()
            .await
            .media
            .insert(asset.id, asset.clone());
        Ok(asset)
    }

    async fn media_by_id(&self, id: Uuid) -> ApiResult<Option<MediaAsset>> {
        Ok(self.data.read().await.media.get(&id).cloned())
    }

    async fn update_media(&self, asset: &MediaAsset) -> ApiResult<()> {
        self.data
            .write()
            .await
            .media
            .insert(asset.id, asset.clone());
        Ok(())
    }

    async fn create_notification(&self, notification: Notification) -> ApiResult<Notification> {
        self.data
            .write()
            .await
            .notifications
            .insert(notification.id, notification.clone());
        Ok(notification)
    }

    async fn notifications_of_user(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> ApiResult<Vec<Notification>> {
        let mut items: Vec<_> = self
            .data
            .read()
            .await
            .notifications
            .values()
            .filter(|n| n.user_id == user_id && n.channel == "in_app")
            .cloned()
            .collect();
        items.sort_by_key(|n| std::cmp::Reverse(n.created_at));
        items.truncate(usize::try_from(limit.max(0)).unwrap_or(0));
        Ok(items)
    }

    async fn queued_email_notifications(&self, limit: i64) -> ApiResult<Vec<Notification>> {
        // Only due rows: a future `next_attempt_at` (retry backoff) waits.
        let now = chrono::Utc::now();
        let mut items: Vec<_> = self
            .data
            .read()
            .await
            .notifications
            .values()
            .filter(|n| {
                n.channel == "email"
                    && n.status == "queued"
                    && n.next_attempt_at.is_none_or(|due| due <= now)
            })
            .cloned()
            .collect();
        items.sort_by_key(|n| n.created_at);
        items.truncate(usize::try_from(limit.max(0)).unwrap_or(0));
        Ok(items)
    }

    async fn update_notification(&self, notification: &Notification) -> ApiResult<()> {
        self.data
            .write()
            .await
            .notifications
            .insert(notification.id, notification.clone());
        Ok(())
    }

    async fn create_audit_entry(&self, entry: AuditEntry) -> ApiResult<()> {
        self.data.write().await.audit.push(entry);
        Ok(())
    }

    async fn audit_entries_of_org(
        &self,
        organization_id: Uuid,
        limit: i64,
    ) -> ApiResult<Vec<AuditEntry>> {
        let mut items: Vec<_> = self
            .data
            .read()
            .await
            .audit
            .iter()
            .filter(|e| e.organization_id == Some(organization_id))
            .cloned()
            .collect();
        items.sort_by_key(|e| std::cmp::Reverse(e.created_at));
        items.truncate(usize::try_from(limit.max(0)).unwrap_or(0));
        Ok(items)
    }

    async fn put_planning_entity(&self, entity: PlanningEntity) -> ApiResult<PlanningEntity> {
        self.data
            .write()
            .await
            .planning
            .insert((entity.kind.clone(), entity.id), entity.clone());
        Ok(entity)
    }

    async fn planning_entity(&self, kind: &str, id: Uuid) -> ApiResult<Option<PlanningEntity>> {
        Ok(self
            .data
            .read()
            .await
            .planning
            .get(&(kind.to_owned(), id))
            .cloned())
    }

    async fn planning_entities(
        &self,
        kind: &str,
        project_id: Uuid,
    ) -> ApiResult<Vec<PlanningEntity>> {
        let mut items: Vec<_> = self
            .data
            .read()
            .await
            .planning
            .values()
            .filter(|e| e.kind == kind && e.project_id == project_id)
            .cloned()
            .collect();
        items.sort_by_key(|e| e.created_at);
        Ok(items)
    }

    async fn planning_entities_all(&self, kind: &str) -> ApiResult<Vec<PlanningEntity>> {
        let mut items: Vec<_> = self
            .data
            .read()
            .await
            .planning
            .values()
            .filter(|e| e.kind == kind)
            .cloned()
            .collect();
        items.sort_by_key(|e| e.created_at);
        Ok(items)
    }

    async fn delete_planning_entity(&self, kind: &str, id: Uuid) -> ApiResult<()> {
        self.data
            .write()
            .await
            .planning
            .remove(&(kind.to_owned(), id));
        Ok(())
    }

    async fn put_marketplace_entity(
        &self,
        entity: MarketplaceEntity,
    ) -> ApiResult<MarketplaceEntity> {
        self.data
            .write()
            .await
            .marketplace
            .insert((entity.kind.clone(), entity.id), entity.clone());
        Ok(entity)
    }

    async fn marketplace_entity(
        &self,
        kind: &str,
        id: Uuid,
    ) -> ApiResult<Option<MarketplaceEntity>> {
        Ok(self
            .data
            .read()
            .await
            .marketplace
            .get(&(kind.to_owned(), id))
            .cloned())
    }

    async fn marketplace_entities(&self, kind: &str) -> ApiResult<Vec<MarketplaceEntity>> {
        let mut items: Vec<_> = self
            .data
            .read()
            .await
            .marketplace
            .values()
            .filter(|e| e.kind == kind)
            .cloned()
            .collect();
        items.sort_by_key(|e| e.created_at);
        Ok(items)
    }

    async fn delete_marketplace_entity(&self, kind: &str, id: Uuid) -> ApiResult<()> {
        self.data
            .write()
            .await
            .marketplace
            .remove(&(kind.to_owned(), id));
        Ok(())
    }

    async fn record_booking_completion(&self, completion: BookingCompletion) -> ApiResult<()> {
        let now = chrono::Utc::now();
        let entity = MarketplaceEntity {
            kind: "booking_completions".to_owned(),
            id: completion.booking_id,
            scope_id: Some(completion.organization_id),
            payload: serde_json::json!({
                "bookingId": completion.booking_id,
                "weddingProjectId": completion.wedding_project_id,
                "coupleUserId": completion.couple_user_id,
                "organizationId": completion.organization_id,
                "completedAt": completion.completed_at,
            }),
            created_at: now,
            updated_at: now,
        };
        self.put_marketplace_entity(entity).await?;
        Ok(())
    }
    async fn create_reservation_if_free(
        &self,
        entity: MarketplaceEntity,
        resource_id: Uuid,
        buffered_start: chrono::DateTime<chrono::Utc>,
        buffered_end: chrono::DateTime<chrono::Utc>,
    ) -> ApiResult<bool> {
        // One write lock covers overlap check + insert: concurrent hold
        // creates for the same resource serialize here and exactly one
        // of an overlapping pair succeeds (feature #55).
        let mut data = self.data.write().await;
        let overlaps = data.marketplace.values().any(|existing| {
            if existing.kind != "resource_reservations"
                || existing.payload.get("status").and_then(|v| v.as_str()) != Some("active")
                || existing
                    .payload
                    .get("resourceId")
                    .and_then(|v| v.as_str())
                    .and_then(|raw| Uuid::parse_str(raw).ok())
                    != Some(resource_id)
            {
                return false;
            }
            let parse = |key: &str| {
                existing
                    .payload
                    .get(key)
                    .and_then(|v| v.as_str())
                    .and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok())
                    .map(|value| value.with_timezone(&chrono::Utc))
            };
            match (parse("startsAt"), parse("endsAt")) {
                (Some(start), Some(end)) => buffered_start < end && start < buffered_end,
                _ => false,
            }
        });
        if overlaps {
            return Ok(false);
        }
        data.marketplace
            .insert((entity.kind.clone(), entity.id), entity);
        Ok(true)
    }

    async fn release_reservation(&self, reservation_id: Uuid) -> ApiResult<()> {
        let mut data = self.data.write().await;
        if let Some(entity) = data
            .marketplace
            .get_mut(&("resource_reservations".to_owned(), reservation_id))
        {
            if let Some(object) = entity.payload.as_object_mut() {
                object.insert("status".to_owned(), serde_json::json!("released"));
                object.insert(
                    "releasedAt".to_owned(),
                    serde_json::json!(chrono::Utc::now()),
                );
            }
            entity.updated_at = chrono::Utc::now();
        }
        Ok(())
    }
}
