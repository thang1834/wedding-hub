//! PostgreSQL store (feature #2). Runtime sqlx queries only (no `query!`
//! macros, so the crate builds without a live database or offline cache).
//! Tenant-owned queries always filter by `organization_id`.

use crate::config::AppConfig;
use crate::error::{ApiError, ApiResult};
use crate::models::{
    AuditEntry, BookingCompletion, Branch, ChecklistTemplate, District, MarketplaceEntity,
    MediaAsset, Membership, Notification, OneTimeToken, Organization, PlanningEntity, Province,
    RefreshToken, ServiceCategory, User,
};
use crate::store::{SharedStore, Store};
use async_trait::async_trait;
use sqlx::postgres::{PgPool, PgPoolOptions, PgRow};
use sqlx::Row;
use sqlx::SqlSafeStr;
use std::sync::Arc;
use uuid::Uuid;

pub struct PgStore {
    pool: PgPool,
}

/// Connect and run embedded migrations. Returns a plain error string for
/// startup (fail-fast in main) rather than an API envelope.
pub async fn connect_and_migrate(config: &AppConfig) -> Result<SharedStore, String> {
    let database_url = config
        .database_url
        .as_deref()
        .ok_or_else(|| "DATABASE_URL is not set".to_owned())?;
    let pool = PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .connect(database_url)
        .await
        .map_err(|e| format!("failed to connect to PostgreSQL: {e}"))?;
    // Embedded migrations without the `migrate!` macro (the crate is built
    // without sqlx's `macros` feature): same files, same checksums, same
    // `_sqlx_migrations` bookkeeping as the macro would produce.
    let migrator = sqlx::migrate::Migrator {
        migrations: std::borrow::Cow::Owned(vec![
            sqlx::migrate::Migration::new(
                1,
                "init".into(),
                sqlx::migrate::MigrationType::Simple,
                include_str!("../migrations/0001_init.sql").into_sql_str(),
                false,
            ),
            sqlx::migrate::Migration::new(
                2,
                "seed reference".into(),
                sqlx::migrate::MigrationType::Simple,
                include_str!("../migrations/0002_seed_reference.sql").into_sql_str(),
                false,
            ),
            sqlx::migrate::Migration::new(
                3,
                "planning".into(),
                sqlx::migrate::MigrationType::Simple,
                include_str!("../migrations/0003_planning.sql").into_sql_str(),
                false,
            ),
            sqlx::migrate::Migration::new(
                4,
                "marketplace".into(),
                sqlx::migrate::MigrationType::Simple,
                include_str!("../migrations/0004_marketplace.sql").into_sql_str(),
                false,
            ),
            sqlx::migrate::Migration::new(
                5,
                "booking".into(),
                sqlx::migrate::MigrationType::Simple,
                include_str!("../migrations/0005_booking.sql").into_sql_str(),
                false,
            ),
        ]),
        ..sqlx::migrate::Migrator::DEFAULT
    };
    migrator
        .run(&pool)
        .await
        .map_err(|e| format!("failed to run migrations: {e}"))?;
    Ok(Arc::new(PgStore { pool }))
}

/// Map a sqlx error to the API envelope, translating unique violations to
/// the stable conflict codes by constraint/index name when available.
fn map_error(context: &str, error: &sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(db) = error {
        if db.is_unique_violation() {
            return match db.constraint() {
                Some("users_email_unique") => {
                    ApiError::conflict("EMAIL_TAKEN", "Email này đã được đăng ký.")
                }
                Some("users_phone_unique") => {
                    ApiError::conflict("PHONE_TAKEN", "Số điện thoại này đã được đăng ký.")
                }
                Some("organization_members_active_unique") => ApiError::conflict(
                    "MEMBERSHIP_EXISTS",
                    "Người này đã là thành viên của tổ chức.",
                ),
                Some("organizations_slug_key") => {
                    ApiError::conflict("SLUG_TAKEN", "Đường dẫn (slug) này đã được sử dụng.")
                }
                _ => ApiError::conflict("CONFLICT", "Dữ liệu đã tồn tại hoặc bị trùng."),
            };
        }
    }
    ApiError::internal(context, error)
}

fn user_from_row(row: &PgRow) -> User {
    User {
        id: row.get("id"),
        email: row.get("email"),
        phone: row.get("phone"),
        password_hash: row.get("password_hash"),
        display_name: row.get("display_name"),
        email_verified_at: row.get("email_verified_at"),
        phone_verified_at: row.get("phone_verified_at"),
        platform_role: row.get("platform_role"),
        status: row.get("status"),
        created_at: row.get("created_at"),
    }
}

fn refresh_token_from_row(row: &PgRow) -> RefreshToken {
    RefreshToken {
        id: row.get("id"),
        user_id: row.get("user_id"),
        token_hash: row.get("token_hash"),
        device_label: row.get("device_label"),
        expires_at: row.get("expires_at"),
        revoked_at: row.get("revoked_at"),
        replaced_by: row.get("replaced_by"),
        created_at: row.get("created_at"),
        last_used_at: row.get("last_used_at"),
    }
}

fn one_time_token_from_row(row: &PgRow) -> OneTimeToken {
    OneTimeToken {
        id: row.get("id"),
        user_id: row.get("user_id"),
        purpose: row.get("purpose"),
        token_hash: row.get("token_hash"),
        expires_at: row.get("expires_at"),
        used_at: row.get("used_at"),
        created_at: row.get("created_at"),
    }
}

fn organization_from_row(row: &PgRow) -> Organization {
    Organization {
        id: row.get("id"),
        name: row.get("name"),
        slug: row.get("slug"),
        kind: row.get("kind"),
        status: row.get("status"),
        created_by: row.get("created_by"),
        created_at: row.get("created_at"),
    }
}

fn branch_from_row(row: &PgRow) -> Branch {
    Branch {
        id: row.get("id"),
        organization_id: row.get("organization_id"),
        name: row.get("name"),
        address: row.get("address"),
        province_code: row.get("province_code"),
        phone: row.get("phone"),
        is_primary: row.get("is_primary"),
        created_at: row.get("created_at"),
    }
}

fn membership_from_row(row: &PgRow) -> Membership {
    Membership {
        id: row.get("id"),
        organization_id: row.get("organization_id"),
        user_id: row.get("user_id"),
        role: row.get("role"),
        branch_id: row.get("branch_id"),
        status: row.get("status"),
        created_at: row.get("created_at"),
    }
}

fn media_from_row(row: &PgRow) -> MediaAsset {
    MediaAsset {
        id: row.get("id"),
        organization_id: row.get("organization_id"),
        owner_user_id: row.get("owner_user_id"),
        storage_key: row.get("storage_key"),
        original_filename: row.get("original_filename"),
        content_type: row.get("content_type"),
        size_bytes: row.get("size_bytes"),
        status: row.get("status"),
        visibility: row.get("visibility"),
        variants: row.get("variants"),
        created_at: row.get("created_at"),
    }
}

fn notification_from_row(row: &PgRow) -> Notification {
    Notification {
        id: row.get("id"),
        user_id: row.get("user_id"),
        organization_id: row.get("organization_id"),
        channel: row.get("channel"),
        event_type: row.get("event_type"),
        title: row.get("title"),
        body: row.get("body"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        sent_at: row.get("sent_at"),
        attempts: row.get("attempts"),
        next_attempt_at: row.get("next_attempt_at"),
        last_error: row.get("last_error"),
    }
}

/// Whitelist mapping a planning kind to its table. Kinds come from code,
/// never from user input; anything else is rejected before SQL is built.
fn planning_table(kind: &str) -> ApiResult<&'static str> {
    Ok(match kind {
        "wedding_projects" => "wedding_projects",
        "wedding_events" => "wedding_events",
        "project_members" => "project_members",
        "checklist_items" => "checklist_items",
        "budget_items" => "budget_items",
        "guest_households" => "guest_households",
        "invitation_links" => "invitation_links",
        "wedding_websites" => "wedding_websites",
        "wishes" => "wishes",
        "guest_photos" => "guest_photos",
        "table_plans" => "table_plans",
        "gift_records" => "gift_records",
        "run_of_show_items" => "run_of_show_items",
        "couple_documents" => "couple_documents",
        "moodboard_items" => "moodboard_items",
        "vendor_trackings" => "vendor_trackings",
        "guest_checkins" => "guest_checkins",
        "reminder_logs" => "reminder_logs",
        _ => return Err(ApiError::internal("planning kind", &"unknown kind")),
    })
}

fn planning_from_row(kind: &str, row: &PgRow) -> PlanningEntity {
    PlanningEntity {
        kind: kind.to_owned(),
        id: row.get("id"),
        project_id: row.get("project_id"),
        payload: row.get("payload"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

/// Whitelist mapping a marketplace kind to its table (migration 0004).
/// Kinds come from code, never from user input.
fn marketplace_table(kind: &str) -> ApiResult<&'static str> {
    Ok(match kind {
        "vendor_profiles" => "vendor_profiles",
        "service_packages" => "service_packages",
        "freelancer_profiles" => "freelancer_profiles",
        "guides" => "guides",
        "quote_requests" => "quote_requests",
        "vendor_leads" => "vendor_leads",
        "vendor_quotes" => "vendor_quotes",
        "message_threads" => "message_threads",
        "messages" => "messages",
        "favorites" => "favorites",
        "shortlist_shares" => "shortlist_shares",
        "coupons" => "coupons",
        "coupon_redemptions" => "coupon_redemptions",
        "vendor_combos" => "vendor_combos",
        "reviews" => "reviews",
        "content_reports" => "content_reports",
        "analytics_events" => "analytics_events",
        "booking_completions" => "booking_completions",
        "bookable_resources" => "bookable_resources",
        "blackout_periods" => "blackout_periods",
        "booking_policies" => "booking_policies",
        "holds" => "holds",
        "bookings" => "bookings",
        "booking_change_requests" => "booking_change_requests",
        "contracts" => "contracts",
        "receivables" => "receivables",
        "bank_transactions" => "bank_transactions",
        "reconciliation_cases" => "reconciliation_cases",
        "refunds" => "refunds",
        "invoices" => "invoices",
        "commissions" => "commissions",
        "payouts" => "payouts",
        "waitlist_entries" => "waitlist_entries",
        "disputes" => "disputes",
        "ledger_entries" => "ledger_entries",
        "settlement_documents" => "settlement_documents",
        "resource_reservations" => "resource_reservations",
        "crm_leads" => "crm_leads",
        "staff_profiles" => "staff_profiles",
        "crew_assignments" => "crew_assignments",
        "staff_shifts" => "staff_shifts",
        "leave_requests" => "leave_requests",
        "attendances" => "attendances",
        "compensation_rules" => "compensation_rules",
        "payroll_periods" => "payroll_periods",
        "payslips" => "payslips",
        "garment_units" => "garment_units",
        "fitting_appointments" => "fitting_appointments",
        "garment_handovers" => "garment_handovers",
        "equipment_units" => "equipment_units",
        "equipment_rentals" => "equipment_rentals",
        "photo_sessions" => "photo_sessions",
        "photo_galleries" => "photo_galleries",
        "retouch_jobs" => "retouch_jobs",
        "album_designs" => "album_designs",
        "deliveries" => "deliveries",
        "halls" => "halls",
        "banquet_details" => "banquet_details",
        "food_tastings" => "food_tastings",
        "beo_documents" => "beo_documents",
        "makeup_subjects" => "makeup_subjects",
        "makeup_trials" => "makeup_trials",
        "vehicles" => "vehicles",
        "transport_details" => "transport_details",
        "tray_sets" => "tray_sets",
        "tray_deliveries" => "tray_deliveries",
        "internal_tasks" => "internal_tasks",
        "vendor_templates" => "vendor_templates",
        "resource_transfers" => "resource_transfers",
        "vendor_imports" => "vendor_imports",
        "subscription_plans" => "subscription_plans",
        "org_subscriptions" => "org_subscriptions",
        "subscription_invoices" => "subscription_invoices",
        "sponsored_placements" => "sponsored_placements",
        "referral_codes" => "referral_codes",
        "referral_attributions" => "referral_attributions",
        "partner_commissions" => "partner_commissions",
        "platform_campaigns" => "platform_campaigns",
        "campaign_optins" => "campaign_optins",
        "campaign_redemptions" => "campaign_redemptions",
        "ai_suggestions" => "ai_suggestions",
        "api_keys" => "api_keys",
        "webhook_endpoints" => "webhook_endpoints",
        "webhook_deliveries" => "webhook_deliveries",
        "integration_connections" => "integration_connections",
        "concierge_requests" => "concierge_requests",
        "storefronts" => "storefronts",
        "loyalty_accounts" => "loyalty_accounts",
        "loyalty_entries" => "loyalty_entries",
        "partner_offers" => "partner_offers",
        "partner_offer_leads" => "partner_offer_leads",
        "fraud_signals" => "fraud_signals",
        "feature_flags" => "feature_flags",
        "account_deletion_requests" => "account_deletion_requests",
        "push_subscriptions" => "push_subscriptions",
        "post_wedding_actions" => "post_wedding_actions",
        "notification_preferences" => "notification_preferences",
        "push_deliveries" => "push_deliveries",
        "integration_sync_jobs" => "integration_sync_jobs",
        "custom_domains" => "custom_domains",
        "insurance_requests" => "insurance_requests",
        "insurance_policies" => "insurance_policies",
        _ => return Err(ApiError::internal("marketplace kind", &"unknown kind")),
    })
}

fn marketplace_from_row(kind: &str, row: &PgRow) -> MarketplaceEntity {
    MarketplaceEntity {
        kind: kind.to_owned(),
        id: row.get("id"),
        scope_id: row.get("scope_id"),
        payload: row.get("payload"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn audit_from_row(row: &PgRow) -> AuditEntry {
    AuditEntry {
        id: row.get("id"),
        organization_id: row.get("organization_id"),
        actor_user_id: row.get("actor_user_id"),
        action: row.get("action"),
        resource_type: row.get("resource_type"),
        resource_id: row.get("resource_id"),
        details: row.get("details"),
        created_at: row.get("created_at"),
    }
}

#[async_trait]
impl Store for PgStore {
    fn kind(&self) -> &'static str {
        "postgres"
    }

    async fn create_user(&self, user: User) -> ApiResult<User> {
        sqlx::query(
            "INSERT INTO users (id, email, phone, password_hash, display_name, \
             email_verified_at, phone_verified_at, platform_role, status, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(user.id)
        .bind(&user.email)
        .bind(&user.phone)
        .bind(&user.password_hash)
        .bind(&user.display_name)
        .bind(user.email_verified_at)
        .bind(user.phone_verified_at)
        .bind(&user.platform_role)
        .bind(&user.status)
        .bind(user.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create user", &e))?;
        Ok(user)
    }

    async fn user_by_id(&self, id: Uuid) -> ApiResult<Option<User>> {
        let row = sqlx::query("SELECT id, email, phone, password_hash, display_name, email_verified_at, phone_verified_at, platform_role, status, created_at FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_error("user by id", &e))?;
        Ok(row.as_ref().map(user_from_row))
    }

    async fn user_by_email(&self, email: &str) -> ApiResult<Option<User>> {
        let row = sqlx::query("SELECT id, email, phone, password_hash, display_name, email_verified_at, phone_verified_at, platform_role, status, created_at FROM users WHERE lower(email) = lower($1)")
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("user by email", &e))?;
        Ok(row.as_ref().map(user_from_row))
    }

    async fn user_by_phone(&self, phone: &str) -> ApiResult<Option<User>> {
        let row = sqlx::query("SELECT id, email, phone, password_hash, display_name, email_verified_at, phone_verified_at, platform_role, status, created_at FROM users WHERE phone = $1")
        .bind(phone)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("user by phone", &e))?;
        Ok(row.as_ref().map(user_from_row))
    }

    async fn update_user(&self, user: &User) -> ApiResult<()> {
        sqlx::query(
            "UPDATE users SET email = $2, phone = $3, password_hash = $4, \
             display_name = $5, email_verified_at = $6, phone_verified_at = $7, \
             platform_role = $8, status = $9, updated_at = now() WHERE id = $1",
        )
        .bind(user.id)
        .bind(&user.email)
        .bind(&user.phone)
        .bind(&user.password_hash)
        .bind(&user.display_name)
        .bind(user.email_verified_at)
        .bind(user.phone_verified_at)
        .bind(&user.platform_role)
        .bind(&user.status)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update user", &e))?;
        Ok(())
    }

    async fn create_refresh_token(&self, token: RefreshToken) -> ApiResult<()> {
        sqlx::query(
            "INSERT INTO refresh_tokens (id, user_id, token_hash, device_label, \
             expires_at, revoked_at, replaced_by, created_at, last_used_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(token.id)
        .bind(token.user_id)
        .bind(&token.token_hash)
        .bind(&token.device_label)
        .bind(token.expires_at)
        .bind(token.revoked_at)
        .bind(token.replaced_by)
        .bind(token.created_at)
        .bind(token.last_used_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create refresh token", &e))?;
        Ok(())
    }

    async fn refresh_token_by_hash(&self, hash: &str) -> ApiResult<Option<RefreshToken>> {
        let row = sqlx::query("SELECT id, user_id, token_hash, device_label, expires_at, revoked_at, replaced_by, created_at, last_used_at FROM refresh_tokens WHERE token_hash = $1")
        .bind(hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("refresh token by hash", &e))?;
        Ok(row.as_ref().map(refresh_token_from_row))
    }

    async fn update_refresh_token(&self, token: &RefreshToken) -> ApiResult<()> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = $2, replaced_by = $3, \
             last_used_at = $4 WHERE id = $1",
        )
        .bind(token.id)
        .bind(token.revoked_at)
        .bind(token.replaced_by)
        .bind(token.last_used_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update refresh token", &e))?;
        Ok(())
    }

    async fn refresh_tokens_for_user(&self, user_id: Uuid) -> ApiResult<Vec<RefreshToken>> {
        let rows = sqlx::query(
            "SELECT id, user_id, token_hash, device_label, expires_at, revoked_at, replaced_by, created_at, last_used_at FROM refresh_tokens WHERE user_id = $1 ORDER BY created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("refresh tokens for user", &e))?;
        Ok(rows.iter().map(refresh_token_from_row).collect())
    }

    async fn revoke_all_refresh_tokens(&self, user_id: Uuid) -> ApiResult<()> {
        sqlx::query(
            "UPDATE refresh_tokens SET revoked_at = now() \
             WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("revoke refresh tokens", &e))?;
        Ok(())
    }

    async fn create_one_time_token(&self, token: OneTimeToken) -> ApiResult<()> {
        sqlx::query(
            "INSERT INTO one_time_tokens (id, user_id, purpose, token_hash, \
             expires_at, used_at, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(token.id)
        .bind(token.user_id)
        .bind(&token.purpose)
        .bind(&token.token_hash)
        .bind(token.expires_at)
        .bind(token.used_at)
        .bind(token.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create one-time token", &e))?;
        Ok(())
    }

    async fn one_time_token_by_hash(
        &self,
        purpose: &str,
        hash: &str,
    ) -> ApiResult<Option<OneTimeToken>> {
        let row = sqlx::query(
            "SELECT id, user_id, purpose, token_hash, expires_at, used_at, created_at \
             FROM one_time_tokens WHERE purpose = $1 AND token_hash = $2",
        )
        .bind(purpose)
        .bind(hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("one-time token by hash", &e))?;
        Ok(row.as_ref().map(one_time_token_from_row))
    }

    async fn update_one_time_token(&self, token: &OneTimeToken) -> ApiResult<()> {
        sqlx::query("UPDATE one_time_tokens SET used_at = $2 WHERE id = $1")
            .bind(token.id)
            .bind(token.used_at)
            .execute(&self.pool)
            .await
            .map_err(|e| map_error("update one-time token", &e))?;
        Ok(())
    }

    async fn create_organization(&self, org: Organization) -> ApiResult<Organization> {
        sqlx::query(
            "INSERT INTO organizations (id, name, slug, kind, status, created_by, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(org.id)
        .bind(&org.name)
        .bind(&org.slug)
        .bind(&org.kind)
        .bind(&org.status)
        .bind(org.created_by)
        .bind(org.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create organization", &e))?;
        Ok(org)
    }

    async fn organization_by_id(&self, id: Uuid) -> ApiResult<Option<Organization>> {
        let row = sqlx::query(
            "SELECT id, name, slug, kind, status, created_by, created_at \
             FROM organizations WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("organization by id", &e))?;
        Ok(row.as_ref().map(organization_from_row))
    }

    async fn update_organization(&self, org: &Organization) -> ApiResult<()> {
        sqlx::query(
            "UPDATE organizations SET name = $2, slug = $3, kind = $4, status = $5 \
             WHERE id = $1",
        )
        .bind(org.id)
        .bind(&org.name)
        .bind(&org.slug)
        .bind(&org.kind)
        .bind(&org.status)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update organization", &e))?;
        Ok(())
    }

    async fn create_branch(&self, branch: Branch) -> ApiResult<Branch> {
        sqlx::query(
            "INSERT INTO branches (id, organization_id, name, address, province_code, \
             phone, is_primary, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(branch.id)
        .bind(branch.organization_id)
        .bind(&branch.name)
        .bind(&branch.address)
        .bind(&branch.province_code)
        .bind(&branch.phone)
        .bind(branch.is_primary)
        .bind(branch.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create branch", &e))?;
        Ok(branch)
    }

    async fn branches_of_org(&self, organization_id: Uuid) -> ApiResult<Vec<Branch>> {
        let rows = sqlx::query(
            "SELECT id, organization_id, name, address, province_code, phone, \
             is_primary, created_at FROM branches \
             WHERE organization_id = $1 ORDER BY created_at",
        )
        .bind(organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("branches of org", &e))?;
        Ok(rows.iter().map(branch_from_row).collect())
    }

    async fn branch_in_org(
        &self,
        organization_id: Uuid,
        branch_id: Uuid,
    ) -> ApiResult<Option<Branch>> {
        let row = sqlx::query(
            "SELECT id, organization_id, name, address, province_code, phone, \
             is_primary, created_at FROM branches \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization_id)
        .bind(branch_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("branch in org", &e))?;
        Ok(row.as_ref().map(branch_from_row))
    }

    async fn update_branch(&self, branch: &Branch) -> ApiResult<()> {
        sqlx::query(
            "UPDATE branches SET name = $3, address = $4, province_code = $5, \
             phone = $6, is_primary = $7 \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(branch.organization_id)
        .bind(branch.id)
        .bind(&branch.name)
        .bind(&branch.address)
        .bind(&branch.province_code)
        .bind(&branch.phone)
        .bind(branch.is_primary)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update branch", &e))?;
        Ok(())
    }

    async fn create_membership(&self, membership: Membership) -> ApiResult<Membership> {
        sqlx::query(
            "INSERT INTO organization_members (id, organization_id, user_id, role, \
             branch_id, status, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(membership.id)
        .bind(membership.organization_id)
        .bind(membership.user_id)
        .bind(&membership.role)
        .bind(membership.branch_id)
        .bind(&membership.status)
        .bind(membership.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create membership", &e))?;
        Ok(membership)
    }

    async fn memberships_of_org(&self, organization_id: Uuid) -> ApiResult<Vec<Membership>> {
        let rows = sqlx::query(
            "SELECT id, organization_id, user_id, role, branch_id, status, created_at \
             FROM organization_members WHERE organization_id = $1 ORDER BY created_at",
        )
        .bind(organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("memberships of org", &e))?;
        Ok(rows.iter().map(membership_from_row).collect())
    }

    async fn memberships_of_user(&self, user_id: Uuid) -> ApiResult<Vec<Membership>> {
        let rows = sqlx::query(
            "SELECT id, organization_id, user_id, role, branch_id, status, created_at \
             FROM organization_members \
             WHERE user_id = $1 AND status = 'active' ORDER BY created_at",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("memberships of user", &e))?;
        Ok(rows.iter().map(membership_from_row).collect())
    }

    async fn membership_in_org(
        &self,
        organization_id: Uuid,
        membership_id: Uuid,
    ) -> ApiResult<Option<Membership>> {
        let row = sqlx::query(
            "SELECT id, organization_id, user_id, role, branch_id, status, created_at \
             FROM organization_members WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization_id)
        .bind(membership_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("membership in org", &e))?;
        Ok(row.as_ref().map(membership_from_row))
    }

    async fn update_membership(&self, membership: &Membership) -> ApiResult<()> {
        sqlx::query(
            "UPDATE organization_members SET role = $3, branch_id = $4, status = $5 \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(membership.organization_id)
        .bind(membership.id)
        .bind(&membership.role)
        .bind(membership.branch_id)
        .bind(&membership.status)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update membership", &e))?;
        Ok(())
    }

    async fn delete_membership(&self, organization_id: Uuid, membership_id: Uuid) -> ApiResult<()> {
        let result =
            sqlx::query("DELETE FROM organization_members WHERE organization_id = $1 AND id = $2")
                .bind(organization_id)
                .bind(membership_id)
                .execute(&self.pool)
                .await
                .map_err(|e| map_error("delete membership", &e))?;
        if result.rows_affected() == 0 {
            return Err(ApiError::not_found());
        }
        Ok(())
    }

    async fn service_categories(&self) -> ApiResult<Vec<ServiceCategory>> {
        let rows = sqlx::query(
            "SELECT code, name_vi, parent_code, sort_order \
             FROM service_categories ORDER BY sort_order, code",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("service categories", &e))?;
        Ok(rows
            .iter()
            .map(|row| ServiceCategory {
                code: row.get("code"),
                name_vi: row.get("name_vi"),
                parent_code: row.get("parent_code"),
                sort_order: row.get("sort_order"),
            })
            .collect())
    }

    async fn provinces(&self) -> ApiResult<Vec<Province>> {
        let rows = sqlx::query("SELECT code, name_vi FROM provinces ORDER BY name_vi")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_error("provinces", &e))?;
        Ok(rows
            .iter()
            .map(|row| Province {
                code: row.get("code"),
                name_vi: row.get("name_vi"),
            })
            .collect())
    }

    async fn districts_of_province(&self, province_code: &str) -> ApiResult<Vec<District>> {
        let rows = sqlx::query(
            "SELECT code, province_code, name_vi FROM districts \
             WHERE province_code = $1 ORDER BY name_vi",
        )
        .bind(province_code)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("districts of province", &e))?;
        Ok(rows
            .iter()
            .map(|row| District {
                code: row.get("code"),
                province_code: row.get("province_code"),
                name_vi: row.get("name_vi"),
            })
            .collect())
    }

    async fn checklist_templates(&self) -> ApiResult<Vec<ChecklistTemplate>> {
        let rows = sqlx::query(
            "SELECT code, name_vi, region, items FROM checklist_templates ORDER BY code",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("checklist templates", &e))?;
        Ok(rows
            .iter()
            .map(|row| ChecklistTemplate {
                code: row.get("code"),
                name_vi: row.get("name_vi"),
                region: row.get("region"),
                items: row.get("items"),
            })
            .collect())
    }

    async fn create_media(&self, asset: MediaAsset) -> ApiResult<MediaAsset> {
        sqlx::query(
            "INSERT INTO media_assets (id, organization_id, owner_user_id, storage_key, \
             original_filename, content_type, size_bytes, status, visibility, variants, \
             created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(asset.id)
        .bind(asset.organization_id)
        .bind(asset.owner_user_id)
        .bind(&asset.storage_key)
        .bind(&asset.original_filename)
        .bind(&asset.content_type)
        .bind(asset.size_bytes)
        .bind(&asset.status)
        .bind(&asset.visibility)
        .bind(&asset.variants)
        .bind(asset.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create media", &e))?;
        Ok(asset)
    }

    async fn media_by_id(&self, id: Uuid) -> ApiResult<Option<MediaAsset>> {
        let row = sqlx::query(
            "SELECT id, organization_id, owner_user_id, storage_key, original_filename, \
             content_type, size_bytes, status, visibility, variants, created_at \
             FROM media_assets WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("media by id", &e))?;
        Ok(row.as_ref().map(media_from_row))
    }

    async fn update_media(&self, asset: &MediaAsset) -> ApiResult<()> {
        sqlx::query(
            "UPDATE media_assets SET status = $2, visibility = $3, variants = $4 \
             WHERE id = $1",
        )
        .bind(asset.id)
        .bind(&asset.status)
        .bind(&asset.visibility)
        .bind(&asset.variants)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update media", &e))?;
        Ok(())
    }

    async fn create_notification(&self, notification: Notification) -> ApiResult<Notification> {
        sqlx::query(
            "INSERT INTO notifications (id, user_id, organization_id, channel, event_type, \
             title, body, status, created_at, sent_at, attempts, next_attempt_at, last_error) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(notification.id)
        .bind(notification.user_id)
        .bind(notification.organization_id)
        .bind(&notification.channel)
        .bind(&notification.event_type)
        .bind(&notification.title)
        .bind(&notification.body)
        .bind(&notification.status)
        .bind(notification.created_at)
        .bind(notification.sent_at)
        .bind(notification.attempts)
        .bind(notification.next_attempt_at)
        .bind(&notification.last_error)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create notification", &e))?;
        Ok(notification)
    }

    async fn notifications_of_user(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> ApiResult<Vec<Notification>> {
        let rows = sqlx::query(
            "SELECT id, user_id, organization_id, channel, event_type, title, body, \
             status, created_at, sent_at, attempts, next_attempt_at, last_error \
             FROM notifications \
             WHERE user_id = $1 AND channel = 'in_app' \
             ORDER BY created_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(limit.max(0))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("notifications of user", &e))?;
        Ok(rows.iter().map(notification_from_row).collect())
    }

    async fn queued_email_notifications(&self, limit: i64) -> ApiResult<Vec<Notification>> {
        let rows = sqlx::query(
            "SELECT id, user_id, organization_id, channel, event_type, title, body, \
             status, created_at, sent_at, attempts, next_attempt_at, last_error \
             FROM notifications \
             WHERE channel = 'email' AND status = 'queued' \
               AND (next_attempt_at IS NULL OR next_attempt_at <= now()) \
             ORDER BY created_at LIMIT $1",
        )
        .bind(limit.max(0))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("queued email notifications", &e))?;
        Ok(rows.iter().map(notification_from_row).collect())
    }

    async fn update_notification(&self, notification: &Notification) -> ApiResult<()> {
        sqlx::query(
            "UPDATE notifications SET status = $2, sent_at = $3, attempts = $4, \
             next_attempt_at = $5, last_error = $6 WHERE id = $1",
        )
        .bind(notification.id)
        .bind(&notification.status)
        .bind(notification.sent_at)
        .bind(notification.attempts)
        .bind(notification.next_attempt_at)
        .bind(&notification.last_error)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("update notification", &e))?;
        Ok(())
    }

    async fn create_audit_entry(&self, entry: AuditEntry) -> ApiResult<()> {
        sqlx::query(
            "INSERT INTO audit_logs (id, organization_id, actor_user_id, action, \
             resource_type, resource_id, details, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(entry.id)
        .bind(entry.organization_id)
        .bind(entry.actor_user_id)
        .bind(&entry.action)
        .bind(&entry.resource_type)
        .bind(&entry.resource_id)
        .bind(&entry.details)
        .bind(entry.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("create audit entry", &e))?;
        Ok(())
    }

    async fn audit_entries_of_org(
        &self,
        organization_id: Uuid,
        limit: i64,
    ) -> ApiResult<Vec<AuditEntry>> {
        let rows = sqlx::query(
            "SELECT id, organization_id, actor_user_id, action, resource_type, \
             resource_id, details, created_at FROM audit_logs \
             WHERE organization_id = $1 ORDER BY created_at DESC LIMIT $2",
        )
        .bind(organization_id)
        .bind(limit.max(0))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("audit entries of org", &e))?;
        Ok(rows.iter().map(audit_from_row).collect())
    }

    async fn put_planning_entity(&self, entity: PlanningEntity) -> ApiResult<PlanningEntity> {
        let table = planning_table(&entity.kind)?;
        let sql = format!(
            "INSERT INTO {table} (id, project_id, payload, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (id) DO UPDATE SET project_id = EXCLUDED.project_id, \
             payload = EXCLUDED.payload, updated_at = EXCLUDED.updated_at"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(entity.id)
            .bind(entity.project_id)
            .bind(&entity.payload)
            .bind(entity.created_at)
            .bind(entity.updated_at)
            .execute(&self.pool)
            .await
            .map_err(|e| map_error("put planning entity", &e))?;
        Ok(entity)
    }

    async fn planning_entity(&self, kind: &str, id: Uuid) -> ApiResult<Option<PlanningEntity>> {
        let table = planning_table(kind)?;
        let sql = format!(
            "SELECT id, project_id, payload, created_at, updated_at FROM {table} WHERE id = $1"
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_error("planning entity", &e))?;
        Ok(row.as_ref().map(|row| planning_from_row(kind, row)))
    }

    async fn planning_entities(
        &self,
        kind: &str,
        project_id: Uuid,
    ) -> ApiResult<Vec<PlanningEntity>> {
        let table = planning_table(kind)?;
        let sql = format!(
            "SELECT id, project_id, payload, created_at, updated_at FROM {table} \
             WHERE project_id = $1 ORDER BY created_at"
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(project_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_error("planning entities", &e))?;
        Ok(rows
            .iter()
            .map(|row| planning_from_row(kind, row))
            .collect())
    }

    async fn planning_entities_all(&self, kind: &str) -> ApiResult<Vec<PlanningEntity>> {
        let table = planning_table(kind)?;
        let sql = format!(
            "SELECT id, project_id, payload, created_at, updated_at FROM {table} \
             ORDER BY created_at"
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_error("planning entities all", &e))?;
        Ok(rows
            .iter()
            .map(|row| planning_from_row(kind, row))
            .collect())
    }

    async fn delete_planning_entity(&self, kind: &str, id: Uuid) -> ApiResult<()> {
        let table = planning_table(kind)?;
        let sql = format!("DELETE FROM {table} WHERE id = $1");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| map_error("delete planning entity", &e))?;
        Ok(())
    }

    async fn put_marketplace_entity(
        &self,
        entity: MarketplaceEntity,
    ) -> ApiResult<MarketplaceEntity> {
        let table = marketplace_table(&entity.kind)?;
        let sql = format!(
            "INSERT INTO {table} (id, scope_id, payload, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (id) DO UPDATE SET scope_id = EXCLUDED.scope_id, \
             payload = EXCLUDED.payload, updated_at = EXCLUDED.updated_at"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(entity.id)
            .bind(entity.scope_id)
            .bind(&entity.payload)
            .bind(entity.created_at)
            .bind(entity.updated_at)
            .execute(&self.pool)
            .await
            .map_err(|e| map_error("put marketplace entity", &e))?;
        Ok(entity)
    }

    async fn marketplace_entity(
        &self,
        kind: &str,
        id: Uuid,
    ) -> ApiResult<Option<MarketplaceEntity>> {
        let table = marketplace_table(kind)?;
        let sql = format!(
            "SELECT id, scope_id, payload, created_at, updated_at FROM {table} WHERE id = $1"
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_error("marketplace entity", &e))?;
        Ok(row.as_ref().map(|row| marketplace_from_row(kind, row)))
    }

    async fn marketplace_entities(&self, kind: &str) -> ApiResult<Vec<MarketplaceEntity>> {
        let table = marketplace_table(kind)?;
        let sql = format!(
            "SELECT id, scope_id, payload, created_at, updated_at FROM {table} \
             ORDER BY created_at"
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_error("marketplace entities", &e))?;
        Ok(rows
            .iter()
            .map(|row| marketplace_from_row(kind, row))
            .collect())
    }

    async fn delete_marketplace_entity(&self, kind: &str, id: Uuid) -> ApiResult<()> {
        let table = marketplace_table(kind)?;
        let sql = format!("DELETE FROM {table} WHERE id = $1");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| map_error("delete marketplace entity", &e))?;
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
        // Atomic anti-double-booking (feature #55): one transaction takes
        // a per-resource advisory lock, re-checks overlap against active
        // reservation payloads, then inserts the JSONB row plus a typed
        // exclusion-range row. The GiST exclusion constraint is the
        // backstop: even if two transactions raced past the check, the
        // second range insert violates it and maps to Ok(false).
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| map_error("begin reservation tx", &e))?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(resource_id.to_string())
            .execute(&mut *tx)
            .await
            .map_err(|e| map_error("reservation advisory lock", &e))?;
        let conflict: Option<i32> = sqlx::query_scalar(
            "SELECT 1 FROM resource_reservations \
             WHERE payload ->> 'resourceId' = $1 \
               AND payload ->> 'status' = 'active' \
               AND (payload ->> 'startsAt')::timestamptz < $3 \
               AND (payload ->> 'endsAt')::timestamptz > $2 \
             LIMIT 1",
        )
        .bind(resource_id.to_string())
        .bind(buffered_start)
        .bind(buffered_end)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| map_error("reservation overlap check", &e))?;
        if conflict.is_some() {
            tx.rollback()
                .await
                .map_err(|e| map_error("reservation rollback", &e))?;
            return Ok(false);
        }
        sqlx::query(
            "INSERT INTO resource_reservations (id, scope_id, payload, created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(entity.id)
        .bind(entity.scope_id)
        .bind(&entity.payload)
        .bind(entity.created_at)
        .bind(entity.updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| map_error("insert reservation", &e))?;
        let range_result = sqlx::query(
            "INSERT INTO resource_reservation_ranges (resource_id, during, reservation_id) \
             VALUES ($1, tstzrange($2, $3, '[)'), $4)",
        )
        .bind(resource_id)
        .bind(buffered_start)
        .bind(buffered_end)
        .bind(entity.id)
        .execute(&mut *tx)
        .await;
        if let Err(error) = range_result {
            let exclusion = matches!(
                &error,
                sqlx::Error::Database(db) if db.code().as_deref() == Some("23P01")
            );
            let _ = tx.rollback().await;
            if exclusion {
                return Ok(false);
            }
            return Err(map_error("insert reservation range", &error));
        }
        tx.commit()
            .await
            .map_err(|e| map_error("commit reservation tx", &e))?;
        Ok(true)
    }

    async fn release_reservation(&self, reservation_id: Uuid) -> ApiResult<()> {
        // Delete the exclusion range and mark the payload released in one
        // transaction so the slot frees exactly when the row says so.
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| map_error("begin release tx", &e))?;
        sqlx::query("DELETE FROM resource_reservation_ranges WHERE reservation_id = $1")
            .bind(reservation_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| map_error("delete reservation range", &e))?;
        sqlx::query(
            "UPDATE resource_reservations \
             SET payload = jsonb_set( \
                     jsonb_set(payload, '{status}', '\"released\"'::jsonb), \
                     '{releasedAt}', to_jsonb(now())), \
                 updated_at = now() \
             WHERE id = $1",
        )
        .bind(reservation_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| map_error("release reservation", &e))?;
        tx.commit()
            .await
            .map_err(|e| map_error("commit release tx", &e))?;
        Ok(())
    }
}
