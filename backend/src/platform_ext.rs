//! External-platform completion work for the four open growth issues:
//!
//! * #101 Web Push: VAPID (RFC 8292) ES256 JWT signing, RFC 8291
//!   `aes128gcm` payload encryption, per-user notification preferences,
//!   delivery-attempt records and expired-subscription cleanup (410).
//!   Sending is real protocol code but UNVERIFIED against a live push
//!   service (no VAPID keys / browser subscription in this environment).
//! * #103 Integrations: Zalo OA send-message client (request builder,
//!   error-code mapping, sync-job records with retry/backoff), Google /
//!   Apple add-to-calendar links, hardened iCal feed, MISA-style generic
//!   accounting CSV + XML export. Zalo stays `configured_unverified`
//!   until a real OA access token proves a send.
//! * #108 Custom domains: status machine
//!   `pending_dns -> verified -> tls_pending -> active` (or `failed`),
//!   DNS TXT verification behind a resolver trait (DNS-over-HTTPS in
//!   production code, fake in tests), TLS provisioning hook trait with an
//!   explicitly not-implemented ACME stub, and Host-header routing
//!   middleware resolving a verified domain to its vendor storefront.
//! * #110 Insurance: partner adapter trait + quote/request flow gated on
//!   `licensedPartner=true`, policy records and disclosure fields. No
//!   adapter is configured, so no quote is ever fabricated: requests are
//!   recorded as `pending_partner` for a licensed partner to fulfil.
//!
//! English identifiers/comments; user-facing messages are Vietnamese.

use crate::audit;
use crate::auth::AuthUser;
use crate::config::{decode_base64url, encode_base64url, VapidConfig};
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::MarketplaceEntity;
use crate::notifications;
use crate::rbac::{Principal, ROLE_PLATFORM_ADMIN, ROLE_VENDOR_MANAGER, ROLE_VENDOR_OWNER};
use crate::routes::RequestId;
use crate::state::AppState;
use aes_gcm::aead::Aead as _;
use aes_gcm::{Aes128Gcm, KeyInit as _, Nonce};
use async_trait::async_trait;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use hkdf::Hkdf;
use p256::ecdsa::{signature::Signer as _, Signature, SigningKey};
use serde_json::{json, Value};
use sha2::Sha256;
use std::collections::HashMap;
use std::fmt::Write as _;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

// Existing kinds (growth.rs / booking.rs).
const PUSH_SUBSCRIPTIONS: &str = "push_subscriptions";
const INTEGRATIONS: &str = "integration_connections";
const STOREFRONTS: &str = "storefronts";
const PARTNER_OFFERS: &str = "partner_offers";
const BOOKINGS: &str = "bookings";
const RECEIVABLES: &str = "receivables";
const INVOICES: &str = "invoices";
// New kinds (migration 0008).
const NOTIFICATION_PREFERENCES: &str = "notification_preferences";
const PUSH_DELIVERIES: &str = "push_deliveries";
const INTEGRATION_SYNC_JOBS: &str = "integration_sync_jobs";
const CUSTOM_DOMAINS: &str = "custom_domains";
const INSURANCE_REQUESTS: &str = "insurance_requests";
const INSURANCE_POLICIES: &str = "insurance_policies";

const MANAGERS: &[&str] = &[ROLE_VENDOR_OWNER, ROLE_VENDOR_MANAGER];
const OWNER: &[&str] = &[ROLE_VENDOR_OWNER];

/// Notification categories a user can mute per channel (#101). Unknown
/// categories in a preferences payload are rejected, never stored.
pub const NOTIFICATION_CATEGORIES: &[&str] = &[
    "booking",
    "payment",
    "message",
    "planning",
    "contract",
    "marketing",
    "system",
];
/// Delivery channels covered by preferences.
pub const NOTIFICATION_CHANNELS: &[&str] = &["in_app", "email", "push", "zalo"];

/// Map an internal event type to its preference category.
pub fn category_of_event(event_type: &str) -> &'static str {
    match event_type {
        "quote_request_received" | "quote_received" | "message_received" => "message",
        "planning_reminder" | "project_member_invited" => "planning",
        "contract_sent" | "contract_signed" | "contract_otp" => "contract",
        "deposit_due" | "payment_overdue" | "payment_received" | "refund_approved"
        | "refund_paid" => "payment",
        "hold_created" | "hold_expiring" | "hold_expired" | "booking_created"
        | "booking_confirmed" | "booking_cancelled" | "waitlist_slot_free" | "dispute_opened" => {
            "booking"
        }
        _ => "system",
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        // #101 Web Push
        .route("/api/v1/push/vapid-public-key", get(vapid_public_key))
        .route(
            "/api/v1/admin/push/vapid-keypair",
            post(admin_generate_vapid_keypair),
        )
        .route(
            "/api/v1/me/notification-preferences",
            get(get_preferences).put(put_preferences),
        )
        .route("/api/v1/me/push/test", post(send_test_push))
        .route("/api/v1/me/push-deliveries", get(list_push_deliveries))
        .route("/api/v1/admin/push/send", post(admin_send_push))
        // #103 Zalo OA + calendar links + accounting export
        .route(
            "/api/v1/organizations/{id}/integrations/zalo/messages",
            post(zalo_send_message),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/sync-jobs",
            get(list_sync_jobs),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/sync-jobs/{job_id}/retry",
            post(retry_sync_job),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/calendar-links",
            get(calendar_links),
        )
        // calendar.ics stays registered in growth.rs; it delegates to
        // `build_ical` below (hardened escaping/folding/DTSTAMP/DTEND).
        .route(
            "/api/v1/organizations/{id}/integrations/accounting.xml",
            get(accounting_xml_handler),
        )
        .route(
            "/api/v1/organizations/{id}/integrations/accounting-export.csv",
            get(accounting_export_csv),
        )
        // #108 custom domains
        .route(
            "/api/v1/organizations/{id}/custom-domains",
            get(list_custom_domains).post(create_custom_domain),
        )
        .route(
            "/api/v1/organizations/{id}/custom-domains/{domain_id}/verify",
            post(verify_custom_domain),
        )
        .route(
            "/api/v1/organizations/{id}/custom-domains/{domain_id}/tls",
            post(request_domain_tls),
        )
        .route("/api/v1/storefront/by-host", get(storefront_by_host))
        // #110 insurance
        .route(
            "/api/v1/insurance/offers/{offer_id}/quote-requests",
            post(create_insurance_request),
        )
        .route("/api/v1/me/insurance/requests", get(my_insurance_requests))
        .route("/api/v1/me/insurance/policies", get(my_insurance_policies))
        .route(
            "/api/v1/admin/insurance/requests",
            get(admin_insurance_requests),
        )
        .route(
            "/api/v1/admin/insurance/requests/{request_id}/policy",
            post(record_insurance_policy),
        )
}

// ---------------------------------------------------------------------------
// Helpers (same conventions as growth.rs)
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
fn set(payload: &mut Value, key: &str, value: Value) {
    if let Some(object) = payload.as_object_mut() {
        object.insert(key.to_owned(), value);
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
fn parse_datetime(raw: Option<&str>) -> Option<DateTime<Utc>> {
    let raw = raw?;
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|value| value.with_timezone(&Utc))
        .or_else(|| {
            NaiveDate::parse_from_str(raw.get(..10)?, "%Y-%m-%d")
                .ok()
                .and_then(|date| date.and_hms_opt(0, 0, 0))
                .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc))
        })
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
/// Entity view with secret-bearing fields stripped. `config` carries
/// per-org integration credentials (Zalo token) and must never echo.
fn entity_view(entity: &MarketplaceEntity) -> Value {
    let mut view = entity.payload.clone();
    if let Some(object) = view.as_object_mut() {
        object.insert("id".to_owned(), json!(entity.id));
        object.insert("createdAt".to_owned(), json!(entity.created_at));
        object.insert("updatedAt".to_owned(), json!(entity.updated_at));
        for secret in ["keyHash", "secret", "tokenHash", "config", "credential"] {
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
fn require_admin(principal: &Principal) -> ApiResult<()> {
    if principal.platform_role.as_deref() == Some(ROLE_PLATFORM_ADMIN) {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}
fn query_str<'a>(query: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    query.get(key).map(String::as_str).filter(|v| !v.is_empty())
}

// ---------------------------------------------------------------------------
// #101 Web Push: preferences
// ---------------------------------------------------------------------------

/// Default preference matrix: everything on except marketing on
/// outbound channels (opt-in), which matches the partner-offer labelling.
fn default_preferences(user_id: Uuid) -> Value {
    let mut categories = serde_json::Map::new();
    for category in NOTIFICATION_CATEGORIES {
        let marketing = *category == "marketing";
        categories.insert(
            (*category).to_owned(),
            json!({
                "in_app": true,
                "email": !marketing,
                "push": !marketing,
                "zalo": !marketing,
            }),
        );
    }
    json!({
        "userId": user_id,
        "channels": { "in_app": true, "email": true, "push": true, "zalo": true },
        "categories": categories,
    })
}

/// Merge a stored preferences payload over the defaults so newly added
/// categories/channels appear without a migration of existing rows.
fn merged_preferences(user_id: Uuid, stored: Option<&Value>) -> Value {
    let mut merged = default_preferences(user_id);
    if let Some(stored) = stored {
        for section in ["channels", "categories"] {
            if let (Some(target), Some(source)) = (
                merged.get_mut(section).and_then(Value::as_object_mut),
                stored.get(section).and_then(Value::as_object),
            ) {
                for (key, value) in source {
                    match (target.get_mut(key), value) {
                        (Some(Value::Object(target_row)), Value::Object(source_row)) => {
                            for (channel, enabled) in source_row {
                                target_row.insert(channel.clone(), enabled.clone());
                            }
                        }
                        (Some(slot), _) => *slot = value.clone(),
                        (None, _) => {}
                    }
                }
            }
        }
    }
    merged
}

/// Load (or synthesize defaults for) one user's preferences.
pub async fn preferences_for(state: &AppState, user_id: Uuid) -> ApiResult<Value> {
    let stored = scoped(state, NOTIFICATION_PREFERENCES, user_id)
        .await?
        .into_iter()
        .next();
    Ok(merged_preferences(
        user_id,
        stored.as_ref().map(|entity| &entity.payload),
    ))
}

/// Whether `channel` may deliver `category` under these preferences.
/// The `system` category (security/account notices) always reaches
/// in-app and email; push/zalo still respect the channel toggle.
pub fn preference_allows(preferences: &Value, channel: &str, category: &str) -> bool {
    let channel_on = preferences
        .get("channels")
        .and_then(|channels| channels.get(channel))
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if !channel_on {
        return false;
    }
    if category == "system" && matches!(channel, "in_app" | "email") {
        return true;
    }
    preferences
        .get("categories")
        .and_then(|categories| categories.get(category))
        .and_then(|row| row.get(channel))
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

/// Validate + persist a preferences update. Accepts the full matrix
/// (`channels` / `categories`) and the legacy flat toggles
/// (`emailEnabled` / `inAppEnabled`) from the GĐ0 endpoint.
pub async fn update_preferences(state: &AppState, user_id: Uuid, body: &Value) -> ApiResult<Value> {
    let mut preferences = preferences_for(state, user_id).await?;
    if let Some(channels) = body.get("channels") {
        let channels = channels.as_object().ok_or_else(|| {
            ApiError::validation("channels", "INVALID_VALUE", "channels phải là object.")
        })?;
        for (channel, enabled) in channels {
            if !NOTIFICATION_CHANNELS.contains(&channel.as_str()) {
                return Err(ApiError::validation(
                    "channels",
                    "INVALID_VALUE",
                    "Kênh thông báo không được hỗ trợ.",
                ));
            }
            let enabled = enabled.as_bool().ok_or_else(|| {
                ApiError::validation("channels", "INVALID_VALUE", "Giá trị kênh phải là boolean.")
            })?;
            set(
                preferences
                    .get_mut("channels")
                    .ok_or_else(ApiError::not_found)?,
                channel,
                json!(enabled),
            );
        }
    }
    if let Some(categories) = body.get("categories") {
        let categories = categories.as_object().ok_or_else(|| {
            ApiError::validation("categories", "INVALID_VALUE", "categories phải là object.")
        })?;
        for (category, row) in categories {
            if !NOTIFICATION_CATEGORIES.contains(&category.as_str()) {
                return Err(ApiError::validation(
                    "categories",
                    "INVALID_VALUE",
                    "Nhóm thông báo không được hỗ trợ.",
                ));
            }
            let row = row.as_object().ok_or_else(|| {
                ApiError::validation(
                    "categories",
                    "INVALID_VALUE",
                    "Mỗi nhóm thông báo phải là object theo kênh.",
                )
            })?;
            for (channel, enabled) in row {
                if !NOTIFICATION_CHANNELS.contains(&channel.as_str()) {
                    return Err(ApiError::validation(
                        "categories",
                        "INVALID_VALUE",
                        "Kênh thông báo không được hỗ trợ.",
                    ));
                }
                let enabled = enabled.as_bool().ok_or_else(|| {
                    ApiError::validation(
                        "categories",
                        "INVALID_VALUE",
                        "Giá trị kênh phải là boolean.",
                    )
                })?;
                let target = preferences
                    .get_mut("categories")
                    .and_then(|all| all.get_mut(category))
                    .ok_or_else(ApiError::not_found)?;
                set(target, channel, json!(enabled));
            }
        }
    }
    // Legacy flat toggles (GĐ0 PATCH endpoint).
    for (field, channel) in [("emailEnabled", "email"), ("inAppEnabled", "in_app")] {
        if let Some(enabled) = body.get(field).and_then(Value::as_bool) {
            set(
                preferences
                    .get_mut("channels")
                    .ok_or_else(ApiError::not_found)?,
                channel,
                json!(enabled),
            );
        }
    }
    let existing = scoped(state, NOTIFICATION_PREFERENCES, user_id)
        .await?
        .into_iter()
        .next();
    match existing {
        Some(mut entity) => {
            entity.payload = preferences.clone();
            save_entity(state, &entity).await?;
        }
        None => {
            create_entity(
                state,
                NOTIFICATION_PREFERENCES,
                Some(user_id),
                preferences.clone(),
            )
            .await?;
        }
    }
    Ok(preferences)
}

async fn get_preferences(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        preferences_for(&state, principal.user_id).await?,
    ))
}

async fn put_preferences(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        update_preferences(&state, principal.user_id, &body).await?,
    ))
}

// ---------------------------------------------------------------------------
// #101 Web Push: VAPID + RFC 8291 encryption
// ---------------------------------------------------------------------------

/// Generate a fresh VAPID key pair (base64url public point + scalar).
/// Used by the admin helper endpoint; the pair is returned once and
/// never stored — the operator puts it in `VAPID_*` env vars.
pub fn generate_vapid_keypair() -> (String, String) {
    loop {
        let scalar: [u8; 32] = rand::random();
        if let Ok(secret) = p256::SecretKey::from_slice(&scalar) {
            return (
                encode_base64url(secret.public_key().to_sec1_bytes().as_ref()),
                encode_base64url(&scalar),
            );
        }
    }
}

/// Origin (`scheme://host[:port]`) of a push endpoint, the VAPID `aud`.
fn endpoint_origin(endpoint: &str) -> Option<String> {
    let (scheme, rest) = endpoint.split_once("://")?;
    if !matches!(scheme, "https" | "http") {
        return None;
    }
    let host = rest.split('/').next().filter(|host| !host.is_empty())?;
    Some(format!("{scheme}://{host}"))
}

/// Build the RFC 8292 `Authorization: vapid t=<jwt>, k=<key>` header
/// value for one push endpoint. ES256 signature is raw `r || s`.
pub fn vapid_authorization(
    config: &VapidConfig,
    endpoint: &str,
    now: DateTime<Utc>,
) -> Result<String, String> {
    let audience =
        endpoint_origin(endpoint).ok_or_else(|| "push endpoint không hợp lệ".to_owned())?;
    let header = encode_base64url(br#"{"typ":"JWT","alg":"ES256"}"#);
    let claims = json!({
        "aud": audience,
        // RFC 8292: exp must be <= 24h ahead; 12h is the common choice.
        "exp": (now + Duration::hours(12)).timestamp(),
        "sub": config.subject,
    });
    let signing_input = format!(
        "{header}.{}",
        encode_base64url(claims.to_string().as_bytes())
    );
    let private_bytes = decode_base64url(&config.private_key)?;
    let signing_key = SigningKey::from_slice(&private_bytes)
        .map_err(|_| "VAPID_PRIVATE_KEY không hợp lệ".to_owned())?;
    let signature: Signature = signing_key.sign(signing_input.as_bytes());
    let jwt = format!(
        "{signing_input}.{}",
        encode_base64url(signature.to_bytes().as_ref())
    );
    Ok(format!("vapid t={jwt}, k={}", config.public_key))
}

/// Encrypt one push payload per RFC 8291 (`aes128gcm`, single record).
/// `ua_public` is the subscription `keys.p256dh` (65-byte point),
/// `auth_secret` is `keys.auth` (>= 16 bytes). Returns the full
/// RFC 8188 body: salt || rs || idlen || ephemeral public || ciphertext.
pub fn encrypt_push_payload(
    ua_public: &[u8],
    auth_secret: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    // Fresh ephemeral application-server key pair per message.
    let (ephemeral_secret, ephemeral_public) = loop {
        let scalar: [u8; 32] = rand::random();
        if let Ok(secret) = p256::SecretKey::from_slice(&scalar) {
            let public = secret.public_key().to_sec1_bytes().to_vec();
            break (secret, public);
        }
    };
    let salt: [u8; 16] = rand::random();
    encrypt_push_payload_with(
        ua_public,
        auth_secret,
        plaintext,
        &ephemeral_secret,
        &ephemeral_public,
        &salt,
    )
}

/// Deterministic core of [`encrypt_push_payload`] (fixed ephemeral key +
/// salt) so tests can verify against the RFC 8291 Appendix A vector.
fn encrypt_push_payload_with(
    ua_public: &[u8],
    auth_secret: &[u8],
    plaintext: &[u8],
    ephemeral_secret: &p256::SecretKey,
    ephemeral_public: &[u8],
    salt: &[u8; 16],
) -> Result<Vec<u8>, String> {
    if ua_public.len() != 65 || ua_public.first() != Some(&0x04) {
        return Err("keys.p256dh phải là điểm P-256 65 byte".to_owned());
    }
    if auth_secret.len() < 16 {
        return Err("keys.auth phải dài ít nhất 16 byte".to_owned());
    }
    let ua_key = p256::PublicKey::from_sec1_bytes(ua_public)
        .map_err(|_| "keys.p256dh không phải điểm P-256 hợp lệ".to_owned())?;
    let shared =
        p256::ecdh::diffie_hellman(ephemeral_secret.to_nonzero_scalar(), ua_key.as_affine());
    // RFC 8291 §3.3: IKM via HKDF with the auth secret as salt.
    let mut key_info = Vec::with_capacity(14 + 65 + 65);
    key_info.extend_from_slice(b"WebPush: info\0");
    key_info.extend_from_slice(ua_public);
    key_info.extend_from_slice(ephemeral_public);
    let mut ikm = [0_u8; 32];
    Hkdf::<Sha256>::new(Some(auth_secret), shared.raw_secret_bytes().as_ref())
        .expand(&key_info, &mut ikm)
        .map_err(|_| "HKDF expand thất bại".to_owned())?;
    // RFC 8188 §2.2: CEK + nonce from the message salt.
    let prk = Hkdf::<Sha256>::new(Some(salt), &ikm);
    let mut cek = [0_u8; 16];
    prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
        .map_err(|_| "HKDF expand thất bại".to_owned())?;
    let mut nonce = [0_u8; 12];
    prk.expand(b"Content-Encoding: nonce\0", &mut nonce)
        .map_err(|_| "HKDF expand thất bại".to_owned())?;
    // Single record: plaintext || 0x02 (final-record padding delimiter).
    let mut record = plaintext.to_vec();
    record.push(0x02);
    let cipher = Aes128Gcm::new_from_slice(&cek).map_err(|_| "khóa AES không hợp lệ".to_owned())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), record.as_slice())
        .map_err(|_| "mã hóa payload push thất bại".to_owned())?;
    let mut body = Vec::with_capacity(16 + 4 + 1 + 65 + ciphertext.len());
    body.extend_from_slice(salt);
    body.extend_from_slice(&4096_u32.to_be_bytes()); // record size
    body.push(65); // keyid length = ephemeral public key length
    body.extend_from_slice(ephemeral_public);
    body.extend_from_slice(&ciphertext);
    Ok(body)
}

/// Validate a browser push subscription payload (endpoint + keys).
/// Returns `(endpoint, p256dh_bytes, auth_bytes)`.
pub fn validate_push_subscription(body: &Value) -> ApiResult<(String, Vec<u8>, Vec<u8>)> {
    let endpoint = s(body, "endpoint").unwrap_or_default().trim().to_owned();
    let origin_ok = endpoint.starts_with("https://")
        || endpoint.starts_with("http://localhost")
        || endpoint.starts_with("http://127.0.0.1");
    if !origin_ok || endpoint_origin(&endpoint).is_none() {
        return Err(ApiError::validation(
            "endpoint",
            "INVALID_VALUE",
            "Endpoint push phải dùng https.",
        ));
    }
    let keys = body.get("keys").cloned().unwrap_or_else(|| json!({}));
    let p256dh = decode_base64url(s(&keys, "p256dh").unwrap_or_default()).map_err(|_| {
        ApiError::validation("keys.p256dh", "INVALID_VALUE", "keys.p256dh không hợp lệ.")
    })?;
    if p256dh.len() != 65
        || p256dh.first() != Some(&0x04)
        || p256::PublicKey::from_sec1_bytes(&p256dh).is_err()
    {
        return Err(ApiError::validation(
            "keys.p256dh",
            "INVALID_VALUE",
            "keys.p256dh phải là điểm P-256 65 byte (base64url).",
        ));
    }
    let auth = decode_base64url(s(&keys, "auth").unwrap_or_default()).map_err(|_| {
        ApiError::validation("keys.auth", "INVALID_VALUE", "keys.auth không hợp lệ.")
    })?;
    if auth.len() < 16 {
        return Err(ApiError::validation(
            "keys.auth",
            "INVALID_VALUE",
            "keys.auth phải dài ít nhất 16 byte (base64url).",
        ));
    }
    Ok((endpoint, p256dh, auth))
}

/// Transport for one push POST. Real implementation speaks HTTPS with
/// webpki roots (plain HTTP only for localhost development endpoints);
/// tests drive a fake. Returns the HTTP status code.
#[async_trait]
pub trait PushTransport: Send + Sync {
    async fn post(
        &self,
        endpoint: &str,
        authorization: &str,
        body: &[u8],
        ttl_seconds: u32,
    ) -> Result<u16, String>;
}

/// Production push transport. UNVERIFIED against a live push service
/// (FCM/Mozilla/Apple) until real VAPID keys + a browser subscription
/// exist; the wire format follows RFC 8030/8291/8292.
pub struct HttpPushTransport;

#[async_trait]
impl PushTransport for HttpPushTransport {
    async fn post(
        &self,
        endpoint: &str,
        authorization: &str,
        body: &[u8],
        ttl_seconds: u32,
    ) -> Result<u16, String> {
        let headers = [
            ("authorization", authorization.to_owned()),
            ("content-encoding", "aes128gcm".to_owned()),
            ("content-type", "application/octet-stream".to_owned()),
            ("ttl", ttl_seconds.to_string()),
            ("urgency", "normal".to_owned()),
        ];
        http_post(endpoint, &headers, body).await
    }
}

/// Minimal HTTP/HTTPS POST returning the status code. HTTPS verifies
/// certificates against webpki roots; plain HTTP is localhost-only.
async fn http_post(url: &str, headers: &[(&str, String)], body: &[u8]) -> Result<u16, String> {
    Ok(http_post_full(url, headers, body).await?.0)
}

/// Like [`http_post`] but also returns the response body (chunked
/// transfer decoding included) for JSON APIs such as Zalo OA.
async fn http_post_full(
    url: &str,
    headers: &[(&str, String)],
    body: &[u8],
) -> Result<(u16, Vec<u8>), String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| "URL không hợp lệ".to_owned())?;
    let (host_port, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, "/"),
    };
    let host = host_port.split(':').next().unwrap_or(host_port);
    let mut request = format!(
        "POST {path} HTTP/1.1\r\nhost: {host_port}\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        let _ = write!(request, "{name}: {value}\r\n");
    }
    request.push_str("\r\n");
    let mut wire = request.into_bytes();
    wire.extend_from_slice(body);
    let timeout = std::time::Duration::from_secs(10);
    let response = match scheme {
        "https" => {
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
                .map_err(|error| format!("TLS config failed: {error}"))?
                .with_root_certificates(roots)
                .with_no_client_auth();
            let connector = tokio_rustls::TlsConnector::from(std::sync::Arc::new(config));
            let server_name = rustls::pki_types::ServerName::try_from(host.to_owned())
                .map_err(|_| "host không hợp lệ".to_owned())?;
            let tcp =
                tokio::time::timeout(timeout, tokio::net::TcpStream::connect(&connect_target))
                    .await
                    .map_err(|_| "connect timeout".to_owned())?
                    .map_err(|error| format!("connect failed: {error}"))?;
            let mut stream = tokio::time::timeout(timeout, connector.connect(server_name, tcp))
                .await
                .map_err(|_| "TLS timeout".to_owned())?
                .map_err(|error| format!("TLS failed: {error}"))?;
            stream
                .write_all(&wire)
                .await
                .map_err(|error| format!("write failed: {error}"))?;
            let mut response = Vec::new();
            let _ = tokio::time::timeout(timeout, stream.read_to_end(&mut response)).await;
            response
        }
        "http" if matches!(host, "localhost" | "127.0.0.1") => {
            let mut stream =
                tokio::time::timeout(timeout, tokio::net::TcpStream::connect(host_port))
                    .await
                    .map_err(|_| "connect timeout".to_owned())?
                    .map_err(|error| format!("connect failed: {error}"))?;
            stream
                .write_all(&wire)
                .await
                .map_err(|error| format!("write failed: {error}"))?;
            let mut response = Vec::new();
            let _ = tokio::time::timeout(timeout, stream.read_to_end(&mut response)).await;
            response
        }
        _ => return Err("chỉ hỗ trợ https (http cho localhost)".to_owned()),
    };
    let status = String::from_utf8_lossy(&response)
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "response unreadable".to_owned())?;
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "response unreadable".to_owned())?;
    let head = String::from_utf8_lossy(&response[..split]).to_lowercase();
    let raw_body = &response[split + 4..];
    let body = if head.contains("transfer-encoding: chunked") {
        dechunk(raw_body)
    } else {
        raw_body.to_vec()
    };
    Ok((status, body))
}

/// Queue push deliveries for one event (called from `notifications::notify`
/// after in-app/email rows). Honours preferences; a no-op when the user
/// has no subscriptions or push is muted for the category. Delivery rows
/// are drained by [`spawn_push_worker`]; when VAPID is unconfigured they
/// are recorded `not_configured` instead of pretending to send.
pub async fn enqueue_push_for_event(
    state: &AppState,
    user_id: Uuid,
    event_type: &str,
    title: &str,
    body: &str,
) {
    let category = category_of_event(event_type);
    let Ok(preferences) = preferences_for(state, user_id).await else {
        return;
    };
    if !preference_allows(&preferences, "push", category) {
        return;
    }
    let Ok(subscriptions) = scoped(state, PUSH_SUBSCRIPTIONS, user_id).await else {
        return;
    };
    for subscription in subscriptions {
        if s(&subscription.payload, "status") == Some("expired") {
            continue;
        }
        let status = if state.config.vapid.is_some() {
            "queued"
        } else {
            "not_configured"
        };
        let _ = create_entity(
            state,
            PUSH_DELIVERIES,
            Some(user_id),
            json!({
                "userId": user_id,
                "subscriptionId": subscription.id,
                "eventType": event_type,
                "category": category,
                "title": title,
                "body": body,
                "url": "/",
                "status": status,
                "attempts": 0,
            }),
        )
        .await;
    }
}

/// Attempt one queued push delivery and persist the outcome.
/// 404/410 from the push service means the subscription is gone: it is
/// deleted and the delivery marked `subscription_expired`. 429/5xx and
/// transport errors retry with backoff up to 3 attempts.
pub async fn attempt_push_delivery(
    state: &AppState,
    transport: &dyn PushTransport,
    delivery: &mut MarketplaceEntity,
) -> ApiResult<()> {
    let Some(vapid) = state.config.vapid.as_ref() else {
        set(&mut delivery.payload, "status", json!("not_configured"));
        save_entity(state, delivery).await?;
        return Ok(());
    };
    let subscription_id = uuid_of(&delivery.payload, "subscriptionId");
    let subscription = match subscription_id {
        Some(id) => {
            state
                .store
                .marketplace_entity(PUSH_SUBSCRIPTIONS, id)
                .await?
        }
        None => None,
    };
    let Some(subscription) = subscription else {
        set(
            &mut delivery.payload,
            "status",
            json!("subscription_expired"),
        );
        set(
            &mut delivery.payload,
            "lastError",
            json!("subscription no longer exists"),
        );
        save_entity(state, delivery).await?;
        return Ok(());
    };
    let endpoint = s(&subscription.payload, "endpoint")
        .unwrap_or_default()
        .to_owned();
    let keys = subscription
        .payload
        .get("keys")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let plaintext = json!({
        "title": s(&delivery.payload, "title").unwrap_or_default(),
        "body": s(&delivery.payload, "body").unwrap_or_default(),
        "url": s(&delivery.payload, "url").unwrap_or("/"),
        "eventType": s(&delivery.payload, "eventType").unwrap_or_default(),
        "category": s(&delivery.payload, "category").unwrap_or_default(),
    })
    .to_string();
    let attempts = i(&delivery.payload, "attempts") + 1;
    set(&mut delivery.payload, "attempts", json!(attempts));
    let prepared = (|| -> Result<(String, Vec<u8>), String> {
        let p256dh = decode_base64url(s(&keys, "p256dh").unwrap_or_default())?;
        let auth = decode_base64url(s(&keys, "auth").unwrap_or_default())?;
        let authorization = vapid_authorization(vapid, &endpoint, Utc::now())?;
        let body = encrypt_push_payload(&p256dh, &auth, plaintext.as_bytes())?;
        Ok((authorization, body))
    })();
    let result = match prepared {
        Ok((authorization, body)) => {
            transport
                .post(&endpoint, &authorization, &body, 86_400)
                .await
        }
        Err(reason) => Err(reason),
    };
    match result {
        Ok(status) if (200..300).contains(&status) => {
            set(&mut delivery.payload, "status", json!("sent"));
            set(&mut delivery.payload, "responseStatus", json!(status));
            set(&mut delivery.payload, "sentAt", json!(Utc::now()));
            set(&mut delivery.payload, "lastError", Value::Null);
        }
        Ok(status @ (404 | 410)) => {
            // Subscription expired at the push service: clean it up so
            // future events stop queueing for a dead endpoint.
            let _ = state
                .store
                .delete_marketplace_entity(PUSH_SUBSCRIPTIONS, subscription.id)
                .await;
            set(
                &mut delivery.payload,
                "status",
                json!("subscription_expired"),
            );
            set(&mut delivery.payload, "responseStatus", json!(status));
            set(
                &mut delivery.payload,
                "lastError",
                json!(format!(
                    "push service returned {status}; subscription removed"
                )),
            );
        }
        Ok(status) => {
            set(&mut delivery.payload, "responseStatus", json!(status));
            mark_push_retry(
                delivery,
                attempts,
                &format!("HTTP {status}"),
                status == 429 || status >= 500,
            );
        }
        Err(reason) => mark_push_retry(delivery, attempts, &reason, true),
    }
    save_entity(state, delivery).await?;
    Ok(())
}

fn mark_push_retry(delivery: &mut MarketplaceEntity, attempts: i64, reason: &str, retryable: bool) {
    set(&mut delivery.payload, "lastError", json!(reason));
    if retryable && attempts < 3 {
        set(&mut delivery.payload, "status", json!("queued"));
        let backoff_seconds = 60_i64 * 2_i64.pow(u32::try_from(attempts).unwrap_or(0));
        set(
            &mut delivery.payload,
            "nextAttemptAt",
            json!(Utc::now() + Duration::seconds(backoff_seconds)),
        );
    } else {
        set(&mut delivery.payload, "status", json!("failed"));
    }
}

/// Background worker draining queued push deliveries (30 s tick).
pub fn spawn_push_worker(state: AppState) {
    tokio::spawn(async move {
        let transport = HttpPushTransport;
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            ticker.tick().await;
            if state.config.vapid.is_none() {
                continue;
            }
            let Ok(deliveries) = all(&state, PUSH_DELIVERIES).await else {
                continue;
            };
            for mut delivery in deliveries {
                let due = s(&delivery.payload, "status") == Some("queued")
                    && parse_datetime(s(&delivery.payload, "nextAttemptAt"))
                        .is_none_or(|at| at <= Utc::now());
                if due {
                    let _ = attempt_push_delivery(&state, &transport, &mut delivery).await;
                }
            }
        }
    });
}

async fn vapid_public_key(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        json!({
            "configured": state.config.vapid.is_some(),
            "publicKey": state.config.vapid.as_ref().map(|vapid| vapid.public_key.clone()),
            "note": if state.config.vapid.is_some() {
                "Khóa công khai VAPID cho PushManager.subscribe (applicationServerKey)."
            } else {
                "Chưa cấu hình VAPID_PUBLIC_KEY/VAPID_PRIVATE_KEY/VAPID_SUBJECT; gửi push chưa bật."
            },
        }),
    ))
}

/// Admin helper: mint a VAPID pair to paste into env vars. The private
/// key is returned exactly once and never stored or logged.
async fn admin_generate_vapid_keypair(
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let (public_key, private_key) = generate_vapid_keypair();
    Ok(created(
        &request_id.0,
        json!({
            "publicKey": public_key,
            "privateKey": private_key,
            "env": {
                "VAPID_PUBLIC_KEY": public_key,
                "VAPID_PRIVATE_KEY": private_key,
                "VAPID_SUBJECT": "mailto:ops@example.vn",
            },
            "note": "Lưu privateKey vào biến môi trường VAPID_PRIVATE_KEY ngay; hệ thống không lưu bản sao và không hiển thị lại.",
        }),
    ))
}

async fn send_test_push(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let title = s(&body, "title").unwrap_or("Wedding Hub").to_owned();
    let text = s(&body, "body")
        .unwrap_or("Thông báo thử từ Wedding Hub.")
        .to_owned();
    let subscriptions = scoped(&state, PUSH_SUBSCRIPTIONS, principal.user_id).await?;
    if subscriptions.is_empty() {
        return Err(ApiError::conflict(
            "NO_PUSH_SUBSCRIPTION",
            "Chưa có thiết bị nào đăng ký nhận push cho tài khoản này.",
        ));
    }
    let mut deliveries = Vec::new();
    for subscription in subscriptions {
        let mut delivery = create_entity(
            &state,
            PUSH_DELIVERIES,
            Some(principal.user_id),
            json!({
                "userId": principal.user_id,
                "subscriptionId": subscription.id,
                "eventType": "push_test",
                "category": "system",
                "title": title,
                "body": text,
                "url": s(&body, "url").unwrap_or("/"),
                "status": "queued",
                "attempts": 0,
            }),
        )
        .await?;
        attempt_push_delivery(&state, &HttpPushTransport, &mut delivery).await?;
        deliveries.push(entity_view(
            &get_entity(&state, PUSH_DELIVERIES, delivery.id).await?,
        ));
    }
    Ok(created(
        &request_id.0,
        json!({
            "configured": state.config.vapid.is_some(),
            "deliveries": deliveries,
            "note": "Gửi thật qua push service chưa kiểm chứng cho tới khi có khóa VAPID thật và subscription trình duyệt thật.",
        }),
    ))
}

async fn list_push_deliveries(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let mut items = scoped(&state, PUSH_DELIVERIES, principal.user_id).await?;
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    items.truncate(100);
    Ok(ok(&request_id.0, items_view(&items)))
}

/// Admin broadcast to one user (support/testing), still preference-gated
/// unless `force` is set for a system notice.
async fn admin_send_push(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(&body, &["userId", "title", "body"])?;
    let user_id = uuid_of(&body, "userId")
        .ok_or_else(|| ApiError::validation("userId", "INVALID_VALUE", "userId không hợp lệ."))?;
    let category = s(&body, "category").unwrap_or("system");
    if !NOTIFICATION_CATEGORIES.contains(&category) {
        return Err(ApiError::validation(
            "category",
            "INVALID_VALUE",
            "Nhóm thông báo không được hỗ trợ.",
        ));
    }
    if !b(&body, "force") {
        let preferences = preferences_for(&state, user_id).await?;
        if !preference_allows(&preferences, "push", category) {
            return Err(ApiError::conflict(
                "PUSH_MUTED_BY_USER",
                "Người dùng đã tắt push cho nhóm thông báo này.",
            ));
        }
    }
    let mut deliveries = Vec::new();
    for subscription in scoped(&state, PUSH_SUBSCRIPTIONS, user_id).await? {
        let mut delivery = create_entity(
            &state,
            PUSH_DELIVERIES,
            Some(user_id),
            json!({
                "userId": user_id,
                "subscriptionId": subscription.id,
                "eventType": s(&body, "eventType").unwrap_or("admin_push"),
                "category": category,
                "title": s(&body, "title").unwrap_or_default(),
                "body": s(&body, "body").unwrap_or_default(),
                "url": s(&body, "url").unwrap_or("/"),
                "status": "queued",
                "attempts": 0,
            }),
        )
        .await?;
        attempt_push_delivery(&state, &HttpPushTransport, &mut delivery).await?;
        deliveries.push(entity_view(
            &get_entity(&state, PUSH_DELIVERIES, delivery.id).await?,
        ));
    }
    audit_op(
        &state,
        None,
        principal.user_id,
        "push.admin_send",
        PUSH_DELIVERIES,
        user_id,
    )
    .await;
    Ok(created(
        &request_id.0,
        json!({ "configured": state.config.vapid.is_some(), "deliveries": deliveries }),
    ))
}

// ---------------------------------------------------------------------------
// #103 Zalo OA send-message client + sync jobs
// ---------------------------------------------------------------------------

/// Zalo OA customer-service message endpoint (v3.0). The access token
/// travels in the `access_token` header, never in the URL/body.
pub const ZALO_OA_MESSAGE_URL: &str = "https://openapi.zalo.me/v3.0/oa/message/cs";

/// Build the Zalo OA CS text-message request body.
pub fn zalo_text_message_request(recipient_user_id: &str, text: &str) -> Value {
    json!({
        "recipient": { "user_id": recipient_user_id },
        "message": { "text": text },
    })
}

/// Classification of a Zalo OA response. The numeric codes are Zalo's;
/// the mapping is best-effort and UNVERIFIED against a live OA (no real
/// access token available) — the raw code/message are always preserved
/// on the sync job so nothing is hidden by the classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZaloOutcome {
    pub ok: bool,
    pub error_code: i64,
    pub category: &'static str,
    pub retryable: bool,
    pub message_id: Option<String>,
    pub raw_message: String,
}

pub fn classify_zalo_response(response: &Value) -> ZaloOutcome {
    let error_code = response.get("error").and_then(Value::as_i64).unwrap_or(-1);
    let raw_message = response
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let message_id = response
        .get("data")
        .and_then(|data| data.get("message_id"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    if error_code == 0 {
        return ZaloOutcome {
            ok: true,
            error_code,
            category: "ok",
            retryable: false,
            message_id,
            raw_message,
        };
    }
    // Known OA error families: -201/-216 access-token problems need a
    // human to refresh credentials; recipient errors need a user who
    // follows/interacted with the OA; rate limits retry with backoff.
    let (category, retryable) = match error_code {
        -201 | -216 => ("access_token_invalid_or_expired", false),
        -209 | -210 | -213 | -230 => ("recipient_not_reachable", false),
        -32 | -14014 => ("rate_limited", true),
        _ => ("zalo_error", true),
    };
    ZaloOutcome {
        ok: false,
        error_code,
        category,
        retryable,
        message_id,
        raw_message,
    }
}

/// Transport for one Zalo OA API call; tests drive a fake, production
/// posts JSON over HTTPS. Returns the parsed JSON response body.
#[async_trait]
pub trait ZaloTransport: Send + Sync {
    async fn send_message(&self, access_token: &str, request: &Value) -> Result<Value, String>;
}

pub struct HttpZaloTransport;

#[async_trait]
impl ZaloTransport for HttpZaloTransport {
    async fn send_message(&self, access_token: &str, request: &Value) -> Result<Value, String> {
        let headers = [
            ("access_token", access_token.to_owned()),
            ("content-type", "application/json".to_owned()),
        ];
        let (status, body) = http_post_full(
            ZALO_OA_MESSAGE_URL,
            &headers,
            request.to_string().as_bytes(),
        )
        .await?;
        let parsed: Value = serde_json::from_slice(&body)
            .map_err(|_| format!("Zalo OA response is not JSON (HTTP {status})"))?;
        Ok(parsed)
    }
}

/// Resolve the Zalo access token for an org: per-org connection
/// credential wins, platform env token is the fallback.
async fn zalo_access_token(state: &AppState, org_id: Uuid) -> Option<String> {
    let connections = scoped(state, INTEGRATIONS, org_id).await.ok()?;
    let per_org = connections
        .iter()
        .filter(|entity| s(&entity.payload, "provider") == Some("zalo_oa"))
        .filter_map(|entity| {
            entity
                .payload
                .get("config")
                .and_then(|config| s(config, "credential"))
                .map(str::to_owned)
        })
        .find(|token| !token.is_empty());
    per_org.or_else(|| state.config.zalo_oa_access_token.clone())
}

/// Attempt one Zalo sync job (`send_message`) and persist its state:
/// `succeeded`, `retrying` (backoff, max 5 attempts), `failed`, or
/// `not_configured` when no access token exists anywhere.
pub async fn attempt_zalo_job(
    state: &AppState,
    transport: &dyn ZaloTransport,
    job: &mut MarketplaceEntity,
) -> ApiResult<()> {
    let org_id = job.scope_id.ok_or_else(ApiError::not_found)?;
    let config = job
        .payload
        .get("config")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let recipient = s(&config, "recipientUserId").unwrap_or_default().to_owned();
    let text = s(&config, "text").unwrap_or_default().to_owned();
    let Some(access_token) = zalo_access_token(state, org_id).await else {
        set(&mut job.payload, "status", json!("not_configured"));
        set(
            &mut job.payload,
            "lastError",
            json!("chưa có access token Zalo OA (kết nối tích hợp của tổ chức hoặc ZALO_OA_ACCESS_TOKEN)"),
        );
        save_entity(state, job).await?;
        return Ok(());
    };
    let attempts = i(&job.payload, "attempts") + 1;
    set(&mut job.payload, "attempts", json!(attempts));
    set(&mut job.payload, "status", json!("sending"));
    let request = zalo_text_message_request(&recipient, &text);
    match transport.send_message(&access_token, &request).await {
        Ok(response) => {
            let outcome = classify_zalo_response(&response);
            set(&mut job.payload, "errorCode", json!(outcome.error_code));
            set(&mut job.payload, "errorCategory", json!(outcome.category));
            if outcome.ok {
                set(&mut job.payload, "status", json!("succeeded"));
                set(&mut job.payload, "messageId", json!(outcome.message_id));
                set(&mut job.payload, "sentAt", json!(Utc::now()));
                set(&mut job.payload, "lastError", Value::Null);
                set(&mut job.payload, "verified", json!(true));
            } else {
                mark_sync_retry(
                    job,
                    attempts,
                    &format!(
                        "Zalo error {} ({}): {}",
                        outcome.error_code, outcome.category, outcome.raw_message
                    ),
                    outcome.retryable,
                );
            }
        }
        Err(reason) => mark_sync_retry(job, attempts, &reason, true),
    }
    save_entity(state, job).await?;
    Ok(())
}

fn mark_sync_retry(job: &mut MarketplaceEntity, attempts: i64, reason: &str, retryable: bool) {
    set(&mut job.payload, "lastError", json!(reason));
    if retryable && attempts < 5 {
        set(&mut job.payload, "status", json!("retrying"));
        let backoff_seconds = 60_i64 * 2_i64.pow(u32::try_from(attempts).unwrap_or(0));
        set(
            &mut job.payload,
            "nextAttemptAt",
            json!(Utc::now() + Duration::seconds(backoff_seconds)),
        );
    } else {
        set(&mut job.payload, "status", json!("failed"));
    }
}

/// Background worker retrying due integration sync jobs (60 s tick).
pub fn spawn_integration_worker(state: AppState) {
    tokio::spawn(async move {
        let transport = HttpZaloTransport;
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            ticker.tick().await;
            let Ok(jobs) = all(&state, INTEGRATION_SYNC_JOBS).await else {
                continue;
            };
            for mut job in jobs {
                let due = s(&job.payload, "status") == Some("retrying")
                    && parse_datetime(s(&job.payload, "nextAttemptAt"))
                        .is_none_or(|at| at <= Utc::now());
                if due && s(&job.payload, "provider") == Some("zalo_oa") {
                    let _ = attempt_zalo_job(&state, &transport, &mut job).await;
                }
            }
        }
    });
}

async fn zalo_send_message(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    require_fields(&body, &["recipientUserId", "text"])?;
    let text = s(&body, "text").unwrap_or_default().to_owned();
    if text.chars().count() > 2000 {
        return Err(ApiError::validation(
            "text",
            "INVALID_VALUE",
            "Tin nhắn Zalo tối đa 2000 ký tự.",
        ));
    }
    let mut job = create_entity(
        &state,
        INTEGRATION_SYNC_JOBS,
        Some(org_id),
        json!({
            "organizationId": org_id,
            "provider": "zalo_oa",
            "action": "send_message",
            "status": "queued",
            "attempts": 0,
            "verified": false,
            "note": "configured_unverified cho tới khi một lần gửi thật thành công với access token OA thật.",
            // Recipient + text live in `config` (stripped from views);
            // the job row itself only exposes delivery metadata.
            "config": {
                "recipientUserId": s(&body, "recipientUserId").unwrap_or_default(),
                "text": text,
            },
        }),
    )
    .await?;
    attempt_zalo_job(&state, &HttpZaloTransport, &mut job).await?;
    let job = get_entity(&state, INTEGRATION_SYNC_JOBS, job.id).await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "integration.zalo_send",
        INTEGRATION_SYNC_JOBS,
        job.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&job)))
}

async fn list_sync_jobs(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut items = scoped(&state, INTEGRATION_SYNC_JOBS, org_id).await?;
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    items.truncate(100);
    Ok(ok(&request_id.0, items_view(&items)))
}

async fn retry_sync_job(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, job_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let mut job = get_scoped(&state, INTEGRATION_SYNC_JOBS, org_id, job_id).await?;
    if s(&job.payload, "status") == Some("succeeded") {
        return Err(ApiError::conflict(
            "SYNC_JOB_SUCCEEDED",
            "Job đồng bộ này đã thành công, không gửi lại.",
        ));
    }
    set(&mut job.payload, "attempts", json!(0));
    attempt_zalo_job(&state, &HttpZaloTransport, &mut job).await?;
    let job = get_entity(&state, INTEGRATION_SYNC_JOBS, job_id).await?;
    Ok(ok(&request_id.0, entity_view(&job)))
}

// ---------------------------------------------------------------------------
// #103 Calendar links + hardened iCal
// ---------------------------------------------------------------------------

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

/// (start, end, `all_day`) for a booking payload; `None` when the booking
/// carries no parseable date (such bookings are skipped, never dated
/// "now" as the old feed did).
fn booking_window(payload: &Value) -> Option<(DateTime<Utc>, DateTime<Utc>, bool)> {
    if let Some(start) = parse_datetime(s(payload, "startsAt")) {
        let end = parse_datetime(s(payload, "endsAt"))
            .filter(|end| *end > start)
            .unwrap_or(start + Duration::hours(2));
        return Some((start, end, false));
    }
    let raw = s(payload, "eventDate")?;
    if raw.len() == 10 {
        let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()?;
        let start = date.and_hms_opt(0, 0, 0)?;
        let start = DateTime::from_naive_utc_and_offset(start, Utc);
        return Some((start, start + Duration::days(1), true));
    }
    let start = parse_datetime(Some(raw))?;
    Some((start, start + Duration::hours(2), false))
}

fn booking_title(booking: &MarketplaceEntity) -> String {
    let vendor = s(&booking.payload, "vendorName").unwrap_or_default();
    if vendor.is_empty() {
        format!("Booking cưới {}", booking.id)
    } else {
        format!("Booking cưới — {vendor}")
    }
}

/// Google / Outlook add-to-calendar URLs + a single-event iCal body
/// (Apple Calendar imports the `.ics`) for one booking.
pub fn calendar_links_for_booking(booking: &MarketplaceEntity) -> Option<Value> {
    let (start, end, all_day) = booking_window(&booking.payload)?;
    let title = booking_title(booking);
    let location = s(&booking.payload, "venueAddress")
        .or_else(|| s(&booking.payload, "address"))
        .unwrap_or_default();
    let details = format!(
        "Booking {} trên Wedding Hub (trạng thái: {}).",
        booking.id,
        s(&booking.payload, "status").unwrap_or_default()
    );
    let google_dates = if all_day {
        format!("{}/{}", start.format("%Y%m%d"), end.format("%Y%m%d"))
    } else {
        format!(
            "{}/{}",
            start.format("%Y%m%dT%H%M%SZ"),
            end.format("%Y%m%dT%H%M%SZ")
        )
    };
    let google_url = format!(
        "https://calendar.google.com/calendar/render?action=TEMPLATE&text={}&dates={}&details={}&location={}",
        percent_encode(&title),
        google_dates,
        percent_encode(&details),
        percent_encode(location),
    );
    let outlook_url = format!(
        "https://outlook.live.com/calendar/0/deeplink/compose?path=/calendar/action/compose&rru=addevent&subject={}&startdt={}&enddt={}&body={}&location={}",
        percent_encode(&title),
        percent_encode(&start.to_rfc3339()),
        percent_encode(&end.to_rfc3339()),
        percent_encode(&details),
        percent_encode(location),
    );
    let ics = build_ical(std::slice::from_ref(booking), Utc::now());
    Some(json!({
        "bookingId": booking.id,
        "title": title,
        "startsAt": start,
        "endsAt": end,
        "allDay": all_day,
        "googleUrl": google_url,
        "outlookUrl": outlook_url,
        // Apple Calendar has no add-by-URL; it imports this .ics body
        // (or the org calendar.ics feed via webcal subscription).
        "appleIcs": ics,
    }))
}

async fn calendar_links(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let bookings = scoped(&state, BOOKINGS, org_id).await?;
    let wanted = query_str(&query, "bookingId").and_then(|raw| Uuid::parse_str(raw).ok());
    let items: Vec<Value> = bookings
        .iter()
        .filter(|booking| wanted.is_none_or(|id| booking.id == id))
        .filter_map(calendar_links_for_booking)
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

fn ical_escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace(['\n', '\r'], "\\n")
}

/// Fold one logical iCal line to <= 75-octet physical lines (RFC 5545
/// §3.1), never splitting a UTF-8 sequence; continuations start with a
/// single space.
fn ical_fold(line: &str) -> String {
    let mut out = String::new();
    let mut current_len = 0_usize;
    for ch in line.chars() {
        let width = ch.len_utf8();
        if current_len + width > 75 {
            out.push_str("\r\n ");
            current_len = 1;
        }
        out.push(ch);
        current_len += width;
    }
    out
}

/// Hardened iCal feed for an org's bookings: CRLF, DTSTAMP, DTSTART/
/// DTEND (all-day aware), escaped + folded text, STATUS mapping,
/// bookings without a real date skipped.
pub fn build_ical(bookings: &[MarketplaceEntity], now: DateTime<Utc>) -> String {
    let mut lines: Vec<String> = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//Wedding Hub//VN//EN".to_owned(),
        "CALSCALE:GREGORIAN".to_owned(),
        "METHOD:PUBLISH".to_owned(),
        "X-WR-CALNAME:Wedding Hub".to_owned(),
    ];
    for booking in bookings {
        let Some((start, end, all_day)) = booking_window(&booking.payload) else {
            continue;
        };
        let status = match s(&booking.payload, "status") {
            Some("cancelled" | "refunded") => "CANCELLED",
            Some("confirmed" | "completed" | "deposit_paid") => "CONFIRMED",
            _ => "TENTATIVE",
        };
        lines.push("BEGIN:VEVENT".to_owned());
        lines.push(format!("UID:{}@wedding-hub", booking.id));
        lines.push(format!("DTSTAMP:{}", now.format("%Y%m%dT%H%M%SZ")));
        if all_day {
            lines.push(format!("DTSTART;VALUE=DATE:{}", start.format("%Y%m%d")));
            lines.push(format!("DTEND;VALUE=DATE:{}", end.format("%Y%m%d")));
        } else {
            lines.push(format!("DTSTART:{}", start.format("%Y%m%dT%H%M%SZ")));
            lines.push(format!("DTEND:{}", end.format("%Y%m%dT%H%M%SZ")));
        }
        lines.push(format!("SUMMARY:{}", ical_escape(&booking_title(booking))));
        let location = s(&booking.payload, "venueAddress")
            .or_else(|| s(&booking.payload, "address"))
            .unwrap_or_default();
        if !location.is_empty() {
            lines.push(format!("LOCATION:{}", ical_escape(location)));
        }
        lines.push(format!(
            "DESCRIPTION:{}",
            ical_escape(&format!(
                "Booking {} (trạng thái: {})",
                booking.id,
                s(&booking.payload, "status").unwrap_or_default()
            ))
        ));
        lines.push(format!("STATUS:{status}"));
        lines.push("END:VEVENT".to_owned());
    }
    lines.push("END:VCALENDAR".to_owned());
    let mut out = String::new();
    for line in lines {
        out.push_str(&ical_fold(&line));
        out.push_str("\r\n");
    }
    out
}

// ---------------------------------------------------------------------------
// #103 Accounting export (MISA-style generic CSV + XML)
// ---------------------------------------------------------------------------

/// One accounting document row (invoice or receipt) for export.
/// Amounts are integer VND; VAT is reported as recorded on the invoice
/// (`vatAmountVnd`, default 0 = not split out by the platform — the
/// accountant's software must not invent a VAT split either).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountingRow {
    pub doc_date: String,
    pub doc_no: String,
    pub doc_type: &'static str,
    pub partner_name: String,
    pub partner_tax_code: String,
    pub description: String,
    pub amount_vnd: i64,
    pub vat_amount_vnd: i64,
    pub booking_id: String,
    pub status: String,
}

/// Build export rows from invoices + receivable payments of one org.
/// Generic MISA-style layout (document date/number/type, partner, tax
/// code, description, amount, VAT) — importable into MISA/FAST-style
/// tools after column mapping; not a certified MISA integration.
pub fn accounting_rows(
    invoices: &[MarketplaceEntity],
    receivables: &[MarketplaceEntity],
) -> Vec<AccountingRow> {
    let mut rows = Vec::new();
    for invoice in invoices {
        let issued = parse_datetime(s(&invoice.payload, "issuedAt")).unwrap_or(invoice.created_at);
        rows.push(AccountingRow {
            doc_date: issued.format("%Y-%m-%d").to_string(),
            doc_no: s(&invoice.payload, "number")
                .map_or_else(|| invoice.id.to_string(), str::to_owned),
            doc_type: match s(&invoice.payload, "kind") {
                Some("receipt_only") => "receipt",
                Some("adjustment") => "invoice_adjustment",
                _ => "vat_invoice",
            },
            partner_name: s(&invoice.payload, "buyerName")
                .unwrap_or_default()
                .to_owned(),
            partner_tax_code: s(&invoice.payload, "buyerTaxCode")
                .unwrap_or_default()
                .to_owned(),
            description: format!(
                "Hóa đơn dịch vụ cưới booking {}",
                s(&invoice.payload, "bookingId").unwrap_or_default()
            ),
            amount_vnd: i(&invoice.payload, "amountVnd"),
            vat_amount_vnd: i(&invoice.payload, "vatAmountVnd"),
            booking_id: s(&invoice.payload, "bookingId")
                .unwrap_or_default()
                .to_owned(),
            status: s(&invoice.payload, "status").unwrap_or_default().to_owned(),
        });
    }
    for receivable in receivables {
        for (index, payment) in arr(&receivable.payload, "payments").iter().enumerate() {
            let at = parse_datetime(s(payment, "at")).unwrap_or(receivable.created_at);
            rows.push(AccountingRow {
                doc_date: at.format("%Y-%m-%d").to_string(),
                doc_no: format!(
                    "{}-{}",
                    s(&receivable.payload, "reconciliationCode").unwrap_or_default(),
                    index + 1
                ),
                doc_type: "receipt",
                partner_name: s(payment, "payerName").unwrap_or_default().to_owned(),
                partner_tax_code: String::new(),
                description: format!(
                    "Thu {} booking {} ({})",
                    s(&receivable.payload, "label")
                        .or_else(|| s(&receivable.payload, "kind"))
                        .unwrap_or_default(),
                    s(&receivable.payload, "bookingId").unwrap_or_default(),
                    s(payment, "method").unwrap_or_default(),
                ),
                amount_vnd: i(payment, "amountVnd"),
                vat_amount_vnd: 0,
                booking_id: s(&receivable.payload, "bookingId")
                    .unwrap_or_default()
                    .to_owned(),
                status: s(&receivable.payload, "status")
                    .unwrap_or_default()
                    .to_owned(),
            });
        }
    }
    rows.sort_by(|a, b| a.doc_date.cmp(&b.doc_date).then(a.doc_no.cmp(&b.doc_no)));
    rows
}

fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// MISA-style generic CSV (UTF-8 BOM for Excel, CRLF rows).
pub fn accounting_csv(rows: &[AccountingRow]) -> String {
    let mut out = String::from(
        "\u{feff}doc_date,doc_no,doc_type,partner_name,partner_tax_code,description,amount_vnd,vat_amount_vnd,booking_id,status\r\n",
    );
    for row in rows {
        let cells = [
            row.doc_date.clone(),
            row.doc_no.clone(),
            row.doc_type.to_owned(),
            row.partner_name.clone(),
            row.partner_tax_code.clone(),
            row.description.clone(),
            row.amount_vnd.to_string(),
            row.vat_amount_vnd.to_string(),
            row.booking_id.clone(),
            row.status.clone(),
        ];
        out.push_str(
            &cells
                .iter()
                .map(|cell| csv_cell(cell))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push_str("\r\n");
    }
    out
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// MISA-style generic XML export (same rows as the CSV).
pub fn accounting_xml(
    rows: &[AccountingRow],
    organization_id: Uuid,
    generated_at: DateTime<Utc>,
) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(
        out,
        "<accountingExport organizationId=\"{organization_id}\" generatedAt=\"{}\" currency=\"VND\" source=\"wedding-hub\" format=\"generic-misa-style\">",
        generated_at.to_rfc3339()
    );
    for row in rows {
        out.push_str("  <document>\n");
        let _ = writeln!(out, "    <docDate>{}</docDate>", xml_escape(&row.doc_date));
        let _ = writeln!(out, "    <docNo>{}</docNo>", xml_escape(&row.doc_no));
        let _ = writeln!(out, "    <docType>{}</docType>", row.doc_type);
        let _ = writeln!(
            out,
            "    <partnerName>{}</partnerName>",
            xml_escape(&row.partner_name)
        );
        let _ = writeln!(
            out,
            "    <partnerTaxCode>{}</partnerTaxCode>",
            xml_escape(&row.partner_tax_code)
        );
        let _ = writeln!(
            out,
            "    <description>{}</description>",
            xml_escape(&row.description)
        );
        let _ = writeln!(out, "    <amountVnd>{}</amountVnd>", row.amount_vnd);
        let _ = writeln!(
            out,
            "    <vatAmountVnd>{}</vatAmountVnd>",
            row.vat_amount_vnd
        );
        let _ = writeln!(
            out,
            "    <bookingId>{}</bookingId>",
            xml_escape(&row.booking_id)
        );
        let _ = writeln!(out, "    <status>{}</status>", xml_escape(&row.status));
        out.push_str("  </document>\n");
    }
    out.push_str("</accountingExport>\n");
    out
}

async fn accounting_export_csv(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let rows = accounting_rows(
        &scoped(&state, INVOICES, org_id).await?,
        &scoped(&state, RECEIVABLES, org_id).await?,
    );
    Ok((
        StatusCode::OK,
        [
            ("content-type", "text/csv; charset=utf-8"),
            (
                "content-disposition",
                "attachment; filename=\"accounting-export.csv\"",
            ),
        ],
        accounting_csv(&rows),
    )
        .into_response())
}

async fn accounting_xml_handler(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let rows = accounting_rows(
        &scoped(&state, INVOICES, org_id).await?,
        &scoped(&state, RECEIVABLES, org_id).await?,
    );
    Ok((
        StatusCode::OK,
        [
            ("content-type", "application/xml; charset=utf-8"),
            (
                "content-disposition",
                "attachment; filename=\"accounting-export.xml\"",
            ),
        ],
        accounting_xml(&rows, org_id, Utc::now()),
    )
        .into_response())
}

// ---------------------------------------------------------------------------
// #108 Custom domains: status machine, DNS TXT verify, TLS hook, routing
// ---------------------------------------------------------------------------

/// Domain lifecycle: `pending_dns -> verified -> tls_pending -> active`,
/// any step may land in `failed` with `failureReason`. Only `active`
/// domains route traffic; `verified`/`tls_pending` resolve for preview
/// via the by-host endpoint but are flagged not-yet-live.
pub const DOMAIN_STATUSES: &[&str] =
    &["pending_dns", "verified", "tls_pending", "active", "failed"];

/// Validate + normalize a custom domain (lowercase, no scheme/port/path,
/// labels of letters/digits/hyphens, at least one dot, sane TLD).
pub fn normalize_domain(raw: &str) -> Result<String, String> {
    let domain = raw.trim().trim_end_matches('.').to_lowercase();
    if domain.is_empty() || domain.len() > 253 {
        return Err("tên miền trống hoặc quá dài".to_owned());
    }
    if domain.contains("://")
        || domain.contains('/')
        || domain.contains(':')
        || domain.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("chỉ nhập tên miền, không kèm https://, cổng hay đường dẫn".to_owned());
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return Err("tên miền phải có ít nhất một dấu chấm".to_owned());
    }
    for label in &labels {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(format!("nhãn tên miền không hợp lệ: {label}"));
        }
    }
    let tld = labels.last().copied().unwrap_or_default();
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("đuôi tên miền (TLD) không hợp lệ".to_owned());
    }
    Ok(domain)
}

/// DNS TXT lookup abstraction. Production uses DNS-over-HTTPS
/// (Cloudflare/Google JSON API) so no resolver crate or UDP socket is
/// needed; tests inject a fake. UNVERIFIED against live DNS in this
/// environment (no real domain to check).
#[async_trait]
pub trait DnsTxtResolver: Send + Sync {
    async fn txt_records(&self, name: &str) -> Result<Vec<String>, String>;
}

/// DNS-over-HTTPS resolver (Cloudflare `1.1.1.1/dns-query`, JSON API).
pub struct DohTxtResolver;

#[async_trait]
impl DnsTxtResolver for DohTxtResolver {
    async fn txt_records(&self, name: &str) -> Result<Vec<String>, String> {
        // GET via the shared HTTPS client shape: reuse http_post_full is
        // POST-only, so issue a minimal GET here.
        let url = format!(
            "https://cloudflare-dns.com/dns-query?name={}&type=TXT",
            percent_encode(name)
        );
        let body = https_get(&url, &[("accept", "application/dns-json".to_owned())]).await?;
        parse_doh_txt_response(&body)
    }
}

/// Parse a `DoH` JSON response into TXT record strings (quotes stripped,
/// multi-string records concatenated).
pub fn parse_doh_txt_response(body: &[u8]) -> Result<Vec<String>, String> {
    let parsed: Value =
        serde_json::from_slice(body).map_err(|_| "DoH response is not JSON".to_owned())?;
    let status = parsed.get("Status").and_then(Value::as_i64).unwrap_or(-1);
    if status != 0 {
        return Err(format!("DNS lookup failed with rcode {status}"));
    }
    let mut records = Vec::new();
    if let Some(answers) = parsed.get("Answer").and_then(Value::as_array) {
        for answer in answers {
            // type 16 = TXT
            if answer.get("type").and_then(Value::as_i64) != Some(16) {
                continue;
            }
            if let Some(data) = answer.get("data").and_then(Value::as_str) {
                records.push(data.replace('"', ""));
            }
        }
    }
    Ok(records)
}

async fn https_get(url: &str, headers: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "chỉ hỗ trợ https".to_owned())?;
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
    let mut request = format!("GET {path} HTTP/1.1\r\nhost: {host_port}\r\nconnection: close\r\n");
    for (name, value) in headers {
        let _ = write!(request, "{name}: {value}\r\n");
    }
    request.push_str("\r\n");
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = std::sync::Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|error| format!("TLS config failed: {error}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(std::sync::Arc::new(config));
    let server_name = rustls::pki_types::ServerName::try_from(host.to_owned())
        .map_err(|_| "host không hợp lệ".to_owned())?;
    let timeout = std::time::Duration::from_secs(10);
    let tcp = tokio::time::timeout(timeout, tokio::net::TcpStream::connect(&connect_target))
        .await
        .map_err(|_| "connect timeout".to_owned())?
        .map_err(|error| format!("connect failed: {error}"))?;
    let mut stream = tokio::time::timeout(timeout, connector.connect(server_name, tcp))
        .await
        .map_err(|_| "TLS timeout".to_owned())?
        .map_err(|error| format!("TLS failed: {error}"))?;
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|error| format!("write failed: {error}"))?;
    let mut response = Vec::new();
    let _ = tokio::time::timeout(timeout, stream.read_to_end(&mut response)).await;
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "response unreadable".to_owned())?;
    let head = String::from_utf8_lossy(&response[..split]).to_lowercase();
    let body = &response[split + 4..];
    if head.contains("transfer-encoding: chunked") {
        Ok(dechunk(body))
    } else {
        Ok(body.to_vec())
    }
}

fn dechunk(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(line_end) = rest.windows(2).position(|window| window == b"\r\n") {
        let size_text = String::from_utf8_lossy(&rest[..line_end]).trim().to_owned();
        let Ok(size) = usize::from_str_radix(size_text.split(';').next().unwrap_or("0"), 16) else {
            break;
        };
        if size == 0 {
            break;
        }
        let start = line_end + 2;
        let end = (start + size).min(rest.len());
        out.extend_from_slice(&rest[start..end]);
        rest = &rest[(end + 2).min(rest.len())..];
    }
    out
}

/// TLS provisioning hook. A real implementation would drive ACME
/// (Let's Encrypt HTTP-01/DNS-01) and install the certificate in the
/// reverse proxy; that infrastructure does not exist yet, so the only
/// implementation is the explicit stub below.
#[async_trait]
pub trait TlsProvisioner: Send + Sync {
    async fn provision(&self, domain: &str) -> Result<String, String>;
}

/// ACME stub — NOT IMPLEMENTED. Returns an honest error so domains stay
/// in `tls_pending` with the reason recorded instead of fake-activating.
pub struct AcmeStubProvisioner;

#[async_trait]
impl TlsProvisioner for AcmeStubProvisioner {
    async fn provision(&self, domain: &str) -> Result<String, String> {
        Err(format!(
            "ACME/TLS provisioning chưa được triển khai cho {domain}: cần hạ tầng \
             cấp chứng chỉ (Let's Encrypt) + reverse proxy trước khi tên miền active"
        ))
    }
}

fn domain_view(state: &AppState, entity: &MarketplaceEntity) -> Value {
    let mut view = entity_view(entity);
    let domain = s(&entity.payload, "domain").unwrap_or_default();
    let token = s(&entity.payload, "verificationToken").unwrap_or_default();
    let mut instructions = vec![json!({
        "type": "TXT",
        "name": format!("_wedding-hub-verify.{domain}"),
        "value": token,
        "purpose": "Xác minh quyền sở hữu tên miền",
    })];
    if let Some(target) = state.config.custom_domain_cname_target.as_deref() {
        instructions.push(json!({
            "type": "CNAME",
            "name": domain,
            "value": target,
            "purpose": "Trỏ tên miền về Wedding Hub (sau khi xác minh + cấp TLS)",
        }));
    }
    set(&mut view, "dnsInstructions", json!(instructions));
    view
}

async fn create_custom_domain(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    require_fields(&body, &["domain"])?;
    let domain = normalize_domain(s(&body, "domain").unwrap_or_default())
        .map_err(|reason| ApiError::validation("domain", "INVALID_VALUE", &reason))?;
    // One live claim per domain across the platform.
    let clash = all(&state, CUSTOM_DOMAINS)
        .await?
        .into_iter()
        .any(|entity| {
            s(&entity.payload, "domain") == Some(domain.as_str())
                && s(&entity.payload, "status") != Some("failed")
        });
    if clash {
        return Err(ApiError::conflict(
            "DOMAIN_ALREADY_CLAIMED",
            "Tên miền này đã được đăng ký bởi một tổ chức khác.",
        ));
    }
    let entity = create_entity(
        &state,
        CUSTOM_DOMAINS,
        Some(org_id),
        json!({
            "organizationId": org_id,
            "domain": domain,
            "status": "pending_dns",
            "verificationToken": format!("wedding-hub-verify={}", Uuid::new_v4().simple()),
            "dnsVerifiedAt": Value::Null,
            "tlsStatus": "not_provisioned",
            "failureReason": Value::Null,
            "note": "Thêm bản ghi TXT theo dnsInstructions rồi gọi verify; TLS cấp sau khi DNS xác minh.",
        }),
    )
    .await?;
    audit_op(
        &state,
        Some(org_id),
        principal.user_id,
        "custom_domain.created",
        CUSTOM_DOMAINS,
        entity.id,
    )
    .await;
    Ok(created(&request_id.0, domain_view(&state, &entity)))
}

async fn list_custom_domains(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(org_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, MANAGERS)?;
    let items: Vec<Value> = scoped(&state, CUSTOM_DOMAINS, org_id)
        .await?
        .iter()
        .map(|entity| domain_view(&state, entity))
        .collect();
    Ok(ok(&request_id.0, json!({ "items": items })))
}

/// Verify the TXT record via the given resolver and advance the state
/// machine. Split from the handler so tests inject a fake resolver.
pub async fn verify_domain_with(
    state: &AppState,
    resolver: &dyn DnsTxtResolver,
    entity: &mut MarketplaceEntity,
) -> ApiResult<()> {
    let domain = s(&entity.payload, "domain").unwrap_or_default().to_owned();
    let token = s(&entity.payload, "verificationToken")
        .unwrap_or_default()
        .to_owned();
    let lookup_name = format!("_wedding-hub-verify.{domain}");
    match resolver.txt_records(&lookup_name).await {
        Ok(records) if records.iter().any(|record| record.trim() == token) => {
            set(&mut entity.payload, "status", json!("verified"));
            set(&mut entity.payload, "dnsVerifiedAt", json!(Utc::now()));
            set(&mut entity.payload, "failureReason", Value::Null);
        }
        Ok(_) => {
            // Stay pending_dns: DNS propagation may lag; not a failure.
            set(
                &mut entity.payload,
                "failureReason",
                json!(format!(
                    "Chưa thấy bản ghi TXT {lookup_name} chứa token xác minh (DNS có thể chưa lan truyền)."
                )),
            );
            set(&mut entity.payload, "lastCheckedAt", json!(Utc::now()));
        }
        Err(reason) => {
            set(
                &mut entity.payload,
                "failureReason",
                json!(format!("Tra cứu DNS thất bại: {reason}")),
            );
            set(&mut entity.payload, "lastCheckedAt", json!(Utc::now()));
        }
    }
    save_entity(state, entity).await?;
    Ok(())
}

async fn verify_custom_domain(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, domain_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let mut entity = get_scoped(&state, CUSTOM_DOMAINS, org_id, domain_id).await?;
    if s(&entity.payload, "status") == Some("active") {
        return Ok(ok(&request_id.0, domain_view(&state, &entity)));
    }
    verify_domain_with(&state, &DohTxtResolver, &mut entity).await?;
    let entity = get_entity(&state, CUSTOM_DOMAINS, domain_id).await?;
    Ok(ok(&request_id.0, domain_view(&state, &entity)))
}

/// Request TLS provisioning for a verified domain. With the ACME stub
/// the domain lands in `tls_pending` with the honest reason; a real
/// provisioner would move it to `active` on success.
pub async fn provision_domain_tls_with(
    state: &AppState,
    provisioner: &dyn TlsProvisioner,
    entity: &mut MarketplaceEntity,
) -> ApiResult<()> {
    if s(&entity.payload, "status") == Some("pending_dns") {
        return Err(ApiError::conflict(
            "DOMAIN_NOT_VERIFIED",
            "Tên miền chưa xác minh DNS, chưa thể cấp TLS.",
        ));
    }
    let domain = s(&entity.payload, "domain").unwrap_or_default().to_owned();
    set(&mut entity.payload, "status", json!("tls_pending"));
    set(&mut entity.payload, "tlsStatus", json!("provisioning"));
    match provisioner.provision(&domain).await {
        Ok(certificate_ref) => {
            set(&mut entity.payload, "status", json!("active"));
            set(&mut entity.payload, "tlsStatus", json!("active"));
            set(
                &mut entity.payload,
                "tlsCertificateRef",
                json!(certificate_ref),
            );
            set(&mut entity.payload, "activatedAt", json!(Utc::now()));
            set(&mut entity.payload, "failureReason", Value::Null);
        }
        Err(reason) => {
            // Stay tls_pending (retryable once ACME exists), reason kept.
            set(&mut entity.payload, "tlsStatus", json!("not_provisioned"));
            set(&mut entity.payload, "failureReason", json!(reason));
        }
    }
    save_entity(state, entity).await?;
    Ok(())
}

async fn request_domain_tls(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path((org_id, domain_id)): Path<(Uuid, Uuid)>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_org_roles(&principal, org_id, OWNER)?;
    let mut entity = get_scoped(&state, CUSTOM_DOMAINS, org_id, domain_id).await?;
    provision_domain_tls_with(&state, &AcmeStubProvisioner, &mut entity).await?;
    let entity = get_entity(&state, CUSTOM_DOMAINS, domain_id).await?;
    Ok(ok(&request_id.0, domain_view(&state, &entity)))
}

/// Resolve a Host header value to its storefront: exact custom-domain
/// match in `active` (live) or `verified`/`tls_pending` (preview,
/// flagged), falling back to the legacy storefront `customDomain`
/// config. Returns the storefront view + routing metadata.
pub async fn resolve_host(state: &AppState, host: &str) -> ApiResult<Value> {
    let host = host
        .trim()
        .to_lowercase()
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
        .to_owned();
    if host.is_empty() {
        return Err(ApiError::not_found());
    }
    let domains = all(state, CUSTOM_DOMAINS).await?;
    if let Some(domain) = domains
        .iter()
        .find(|entity| s(&entity.payload, "domain") == Some(host.as_str()))
    {
        let status = s(&domain.payload, "status").unwrap_or_default();
        if !matches!(status, "active" | "verified" | "tls_pending") {
            return Err(ApiError::not_found());
        }
        let org_id = domain.scope_id.ok_or_else(ApiError::not_found)?;
        let storefront = scoped(state, STOREFRONTS, org_id).await?.into_iter().next();
        return Ok(json!({
            "host": host,
            "organizationId": org_id,
            "domainStatus": status,
            "live": status == "active",
            "storefront": storefront.as_ref().map(entity_view),
        }));
    }
    // Legacy storefront customDomain config (pre-#108 flow).
    let storefront = all(state, STOREFRONTS)
        .await?
        .into_iter()
        .find(|entity| s(&entity.payload, "customDomain") == Some(host.as_str()))
        .ok_or_else(ApiError::not_found)?;
    Ok(json!({
        "host": host,
        "organizationId": storefront.scope_id,
        "domainStatus": "legacy_config",
        "live": false,
        "storefront": entity_view(&storefront),
    }))
}

async fn storefront_by_host(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    let host = query_str(&query, "host")
        .map(str::to_owned)
        .or_else(|| {
            headers
                .get("host")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    Ok(ok(&request_id.0, resolve_host(&state, &host).await?))
}

/// Host-routing middleware: when the request Host matches a custom
/// domain, annotate the request with `x-wedding-hub-org-id` /
/// `x-wedding-hub-domain-status` extensions-as-headers for downstream
/// handlers and the web tier. Unknown hosts pass through untouched
/// (the platform's own domains). Lookup failures never block traffic.
pub async fn host_routing_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let host = request
        .headers()
        .get("host")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    // Skip the lookup for local/platform hosts that can never be a
    // vendor custom domain (keeps the common path query-free).
    let bare_host = host.split(':').next().unwrap_or_default();
    let routable = bare_host.contains('.')
        && !matches!(bare_host, "localhost")
        && bare_host.parse::<std::net::IpAddr>().is_err();
    if routable {
        if let Ok(resolved) = resolve_host(&state, &host).await {
            if let Some(org_id) = resolved.get("organizationId").and_then(Value::as_str) {
                if let Ok(value) = org_id.parse() {
                    request.headers_mut().insert("x-wedding-hub-org-id", value);
                }
            }
            if let Some(status) = resolved.get("domainStatus").and_then(Value::as_str) {
                if let Ok(value) = status.parse() {
                    request
                        .headers_mut()
                        .insert("x-wedding-hub-domain-status", value);
                }
            }
        }
    }
    next.run(request).await
}

// ---------------------------------------------------------------------------
// #110 Insurance partner adapter + quote/request flow
// ---------------------------------------------------------------------------

/// Disclosure shown on every insurance surface. Wedding Hub introduces
/// only; underwriting, pricing and claims belong to the licensed
/// partner. No premium is ever computed by this platform.
pub const INSURANCE_DISCLOSURE: &str = "Bảo hiểm do đối tác được cấp phép cung cấp và chịu trách nhiệm; Wedding Hub chỉ giới thiệu yêu cầu, không bán bảo hiểm, không báo phí và không xử lý bồi thường. Phí và điều khoản do đối tác xác nhận trực tiếp với bạn.";

/// Adapter to a licensed insurance partner. No implementation is
/// configured (no partner contract/credentials), so quote requests are
/// recorded `pending_partner` and fulfilled out-of-band / by a future
/// adapter — never answered with a fabricated quote.
#[async_trait]
pub trait InsurancePartnerAdapter: Send + Sync {
    fn partner_name(&self) -> &'static str;
    /// Submit a quote request to the partner; returns the partner's
    /// reference id. Implementations must not invent premiums.
    async fn submit_quote_request(&self, request: &Value) -> Result<String, String>;
}

/// Placeholder adapter used until a licensed partner is contracted.
pub struct UnconfiguredInsurancePartner;

#[async_trait]
impl InsurancePartnerAdapter for UnconfiguredInsurancePartner {
    fn partner_name(&self) -> &'static str {
        "unconfigured"
    }

    async fn submit_quote_request(&self, _request: &Value) -> Result<String, String> {
        Err(
            "chưa có đối tác bảo hiểm được cấp phép nào được kết nối; yêu cầu được lưu chờ đối tác"
                .to_owned(),
        )
    }
}

async fn create_insurance_request(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(offer_id): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    let offer = get_entity(&state, PARTNER_OFFERS, offer_id).await?;
    if s(&offer.payload, "kind") != Some("insurance") {
        return Err(ApiError::validation(
            "offerId",
            "INVALID_VALUE",
            "Ưu đãi này không phải sản phẩm bảo hiểm.",
        ));
    }
    // Hard gate: unlicensed partners cannot receive insurance requests.
    if !b(&offer.payload, "licensedPartner") {
        return Err(ApiError::conflict(
            "PARTNER_NOT_LICENSED",
            "Đối tác bảo hiểm chưa được xác minh giấy phép, chưa thể nhận yêu cầu báo giá.",
        ));
    }
    require_fields(&body, &["fullName", "phone", "eventDate"])?;
    if !b(&body, "consentToShareWithPartner") {
        return Err(ApiError::validation(
            "consentToShareWithPartner",
            "REQUIRED",
            "Cần đồng ý chia sẻ thông tin với đối tác bảo hiểm được cấp phép.",
        ));
    }
    let adapter = UnconfiguredInsurancePartner;
    let mut entity = create_entity(
        &state,
        INSURANCE_REQUESTS,
        Some(principal.user_id),
        json!({
            "userId": principal.user_id,
            "offerId": offer_id,
            "partnerName": s(&offer.payload, "partnerName").unwrap_or_default(),
            "licensedPartner": true,
            "status": "pending_partner",
            "fullName": s(&body, "fullName").unwrap_or_default(),
            "phone": s(&body, "phone").unwrap_or_default(),
            "email": s(&body, "email").unwrap_or_default(),
            "eventDate": s(&body, "eventDate").unwrap_or_default(),
            "venue": s(&body, "venue").unwrap_or_default(),
            "guestCount": i(&body, "guestCount"),
            "coverageInterests": body.get("coverageInterests").cloned().unwrap_or(json!([])),
            "note": s(&body, "note").unwrap_or_default(),
            "consentToShareWithPartner": true,
            "consentAt": Utc::now(),
            "disclosure": INSURANCE_DISCLOSURE,
            "quote": Value::Null,
            "partnerReference": Value::Null,
        }),
    )
    .await?;
    // Try the adapter; unconfigured is the expected state today and the
    // request simply stays pending_partner with the reason recorded.
    match adapter.submit_quote_request(&entity.payload).await {
        Ok(reference) => {
            set(&mut entity.payload, "status", json!("sent_to_partner"));
            set(&mut entity.payload, "partnerReference", json!(reference));
        }
        Err(reason) => {
            set(&mut entity.payload, "adapterNote", json!(reason));
        }
    }
    let entity = save_entity(&state, &entity).await?;
    audit_op(
        &state,
        None,
        principal.user_id,
        "insurance.quote_requested",
        INSURANCE_REQUESTS,
        entity.id,
    )
    .await;
    Ok(created(&request_id.0, entity_view(&entity)))
}

async fn my_insurance_requests(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, INSURANCE_REQUESTS, principal.user_id).await?),
    ))
}

async fn my_insurance_policies(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        items_view(&scoped(&state, INSURANCE_POLICIES, principal.user_id).await?),
    ))
}

async fn admin_insurance_requests(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    let mut items = all(&state, INSURANCE_REQUESTS).await?;
    items.sort_by_key(|entity| std::cmp::Reverse(entity.created_at));
    Ok(ok(&request_id.0, items_view(&items)))
}

/// Record a policy the licensed partner actually issued (admin enters
/// the partner's policy number/terms; the platform never issues one).
async fn record_insurance_policy(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(request_id_entity): Path<Uuid>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<Value>,
) -> ApiResult<Response> {
    require_admin(&principal)?;
    require_fields(
        &body,
        &[
            "policyNumber",
            "insurerName",
            "coverageStart",
            "coverageEnd",
        ],
    )?;
    let mut request = get_entity(&state, INSURANCE_REQUESTS, request_id_entity).await?;
    let user_id = request.scope_id.ok_or_else(ApiError::not_found)?;
    let policy = create_entity(
        &state,
        INSURANCE_POLICIES,
        Some(user_id),
        json!({
            "userId": user_id,
            "requestId": request.id,
            "offerId": request.payload.get("offerId").cloned().unwrap_or(Value::Null),
            "policyNumber": s(&body, "policyNumber").unwrap_or_default(),
            "insurerName": s(&body, "insurerName").unwrap_or_default(),
            "partnerName": s(&request.payload, "partnerName").unwrap_or_default(),
            "licensedPartner": true,
            "status": s(&body, "status").unwrap_or("active"),
            "coverageStart": s(&body, "coverageStart").unwrap_or_default(),
            "coverageEnd": s(&body, "coverageEnd").unwrap_or_default(),
            "premiumVnd": body.get("premiumVnd").cloned().unwrap_or(Value::Null),
            "premiumNote": "Phí do đối tác được cấp phép xác nhận; Wedding Hub không thu phí bảo hiểm.",
            "documentUrl": s(&body, "documentUrl").unwrap_or_default(),
            "disclosure": INSURANCE_DISCLOSURE,
            "recordedBy": principal.user_id,
            "recordedAt": Utc::now(),
        }),
    )
    .await?;
    set(&mut request.payload, "status", json!("policy_issued"));
    set(&mut request.payload, "policyId", json!(policy.id));
    save_entity(&state, &request).await?;
    // Notify the couple through the normal outbox (preference-gated).
    notifications::notify(
        &state,
        user_id,
        None,
        "insurance_policy_issued",
        &[(
            "detail",
            "Đối tác bảo hiểm đã cấp hợp đồng; xem chi tiết trong mục Bảo hiểm của bạn.",
        )],
    )
    .await?;
    Ok(created(&request_id.0, entity_view(&policy)))
}

// ---------------------------------------------------------------------------
// Tests (mock transports/resolvers only — nothing here touches a live
// push service, Zalo OA, DNS, or insurance partner)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::memory_cache;
    use crate::config::AppConfig;
    use crate::store::{MemoryStore, SharedStore};
    use crate::{build_app, AppState};
    use axum::body::Body;
    use axum::http::Request;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    fn test_state() -> (AppState, SharedStore) {
        let store: SharedStore = Arc::new(MemoryStore::new());
        let state = AppState {
            config: Arc::new(AppConfig::for_tests()),
            store: Arc::clone(&store),
            cache: memory_cache(),
        };
        (state, store)
    }

    fn vapid_test_config() -> VapidConfig {
        let (public_key, private_key) = generate_vapid_keypair();
        VapidConfig {
            public_key,
            private_key,
            subject: "mailto:ops@example.vn".to_owned(),
        }
    }

    fn entity(kind: &str, scope_id: Option<Uuid>, payload: Value) -> MarketplaceEntity {
        let now = Utc::now();
        MarketplaceEntity {
            kind: kind.to_owned(),
            id: Uuid::new_v4(),
            scope_id,
            payload,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn rfc8291_appendix_a_vector() {
        // RFC 8291 Appendix A inputs/outputs (base64url, whitespace removed).
        let ua_public =
            decode_base64url("BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4")
                .expect("ua_public");
        let auth = decode_base64url("BTBZMqHH6r4Tts7J_aSIgg").expect("auth");
        let as_private =
            decode_base64url("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw").expect("as_private");
        let as_public =
            decode_base64url("BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8")
                .expect("as_public");
        let salt_vec = decode_base64url("DGv6ra1nlYgDCS1FRnbzlw").expect("salt");
        let salt: [u8; 16] = salt_vec.try_into().expect("16-byte salt");
        let secret = p256::SecretKey::from_slice(&as_private).expect("scalar");
        let body = encrypt_push_payload_with(
            &ua_public,
            &auth,
            b"When I grow up, I want to be a watermelon",
            &secret,
            &as_public,
            &salt,
        )
        .expect("encrypt");
        let expected_header =
            decode_base64url("DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8")
                .expect("header");
        let expected_ciphertext = decode_base64url(
            "8pfeW0KbunFT06SuDKoJH9Ql87S1QUrdirN6GcG7sFz1y1sqLgVi1VhjVkHsUoEsbI_0LpXMuGvnzQ",
        )
        .expect("ciphertext");
        let mut expected = expected_header;
        expected.extend_from_slice(&expected_ciphertext);
        assert_eq!(
            body, expected,
            "RFC 8291 Appendix A body must match byte for byte"
        );
    }

    #[test]
    fn vapid_jwt_signature_and_claims() {
        use p256::ecdsa::signature::Verifier as _;
        let config = vapid_test_config();
        let now = Utc::now();
        let header =
            vapid_authorization(&config, "https://fcm.googleapis.com/fcm/send/abc123", now)
                .expect("authorization");
        let jwt = header
            .strip_prefix("vapid t=")
            .and_then(|rest| rest.split(", k=").next())
            .expect("jwt part");
        assert!(
            header.ends_with(&config.public_key),
            "k= carries public key"
        );
        let parts: Vec<&str> = jwt.split('.').collect();
        assert_eq!(parts.len(), 3, "jwt segments");
        let claims: Value =
            serde_json::from_slice(&decode_base64url(parts[1]).expect("claims b64"))
                .expect("claims json");
        assert_eq!(claims["aud"], json!("https://fcm.googleapis.com"));
        assert_eq!(claims["sub"], json!("mailto:ops@example.vn"));
        let exp = claims["exp"].as_i64().expect("exp");
        assert!(
            exp > now.timestamp() && exp <= now.timestamp() + 24 * 3600,
            "exp window"
        );
        let public = p256::PublicKey::from_sec1_bytes(
            &decode_base64url(&config.public_key).expect("public"),
        )
        .expect("point");
        let verifying = p256::ecdsa::VerifyingKey::from(&public);
        let signature = Signature::from_slice(&decode_base64url(parts[2]).expect("signature b64"))
            .expect("raw r||s signature");
        verifying
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature)
            .expect("ES256 signature verifies");
    }

    #[test]
    fn subscription_validation_rejects_bad_keys() {
        let (public_key, _private) = generate_vapid_keypair();
        let auth = encode_base64url(&[7_u8; 16]);
        let good = json!({
            "endpoint": "https://push.example.vn/send/1",
            "keys": { "p256dh": public_key, "auth": auth },
        });
        assert!(
            validate_push_subscription(&good).is_ok(),
            "valid subscription"
        );
        for bad in [
            json!({ "endpoint": "http://push.example.vn/x", "keys": { "p256dh": public_key, "auth": auth } }),
            json!({ "endpoint": "https://push.example.vn/x", "keys": { "p256dh": "AAAA", "auth": auth } }),
            json!({ "endpoint": "https://push.example.vn/x", "keys": { "p256dh": public_key, "auth": "AA" } }),
        ] {
            assert!(validate_push_subscription(&bad).is_err(), "reject {bad}");
        }
    }

    #[test]
    fn preferences_matrix_defaults_and_gating() {
        let user_id = Uuid::new_v4();
        let prefs = merged_preferences(user_id, None);
        assert!(
            preference_allows(&prefs, "push", "booking"),
            "booking push on"
        );
        assert!(
            !preference_allows(&prefs, "push", "marketing"),
            "marketing push opt-in"
        );
        assert!(
            preference_allows(&prefs, "in_app", "marketing"),
            "marketing in-app on"
        );
        // Stored override merges over defaults; unknown keys ignored.
        let stored = json!({
            "channels": { "push": false, "bogus": true },
            "categories": { "booking": { "email": false } },
        });
        let prefs = merged_preferences(user_id, Some(&stored));
        assert!(
            !preference_allows(&prefs, "push", "booking"),
            "channel toggle wins"
        );
        assert!(
            !preference_allows(&prefs, "email", "booking"),
            "category toggle"
        );
        assert!(
            preference_allows(&prefs, "email", "system"),
            "system email always"
        );
        assert_eq!(category_of_event("hold_expiring"), "booking");
        assert_eq!(category_of_event("payment_overdue"), "payment");
        assert_eq!(category_of_event("email_verify"), "system");
    }

    struct FakePushTransport {
        status: Result<u16, String>,
        calls: Mutex<Vec<(String, usize)>>,
    }

    #[async_trait]
    impl PushTransport for FakePushTransport {
        async fn post(
            &self,
            endpoint: &str,
            _authorization: &str,
            body: &[u8],
            _ttl_seconds: u32,
        ) -> Result<u16, String> {
            self.calls
                .lock()
                .expect("lock")
                .push((endpoint.to_owned(), body.len()));
            self.status.clone()
        }
    }

    async fn seed_subscription(state: &AppState, user_id: Uuid) -> MarketplaceEntity {
        let (public_key, _private) = generate_vapid_keypair();
        create_entity(
            state,
            PUSH_SUBSCRIPTIONS,
            Some(user_id),
            json!({
                "userId": user_id,
                "endpoint": "https://push.example.vn/send/1",
                "keys": { "p256dh": public_key, "auth": encode_base64url(&[9_u8; 16]) },
                "status": "registered",
            }),
        )
        .await
        .expect("subscription")
    }

    async fn seed_delivery(
        state: &AppState,
        user_id: Uuid,
        subscription_id: Uuid,
    ) -> MarketplaceEntity {
        create_entity(
            state,
            PUSH_DELIVERIES,
            Some(user_id),
            json!({
                "userId": user_id, "subscriptionId": subscription_id,
                "eventType": "booking_confirmed", "category": "booking",
                "title": "Đã xác nhận", "body": "Booking của bạn đã được xác nhận.",
                "url": "/", "status": "queued", "attempts": 0,
            }),
        )
        .await
        .expect("delivery")
    }

    #[tokio::test]
    async fn push_delivery_sent_expired_and_retry() {
        let (mut state, _store) = test_state();
        let mut config = AppConfig::for_tests();
        config.vapid = Some(vapid_test_config());
        state.config = Arc::new(config);
        let user_id = Uuid::new_v4();

        // 201 -> sent, encrypted body actually posted.
        let subscription = seed_subscription(&state, user_id).await;
        let mut delivery = seed_delivery(&state, user_id, subscription.id).await;
        let transport = FakePushTransport {
            status: Ok(201),
            calls: Mutex::new(Vec::new()),
        };
        attempt_push_delivery(&state, &transport, &mut delivery)
            .await
            .expect("attempt");
        assert_eq!(s(&delivery.payload, "status"), Some("sent"));
        assert_eq!(transport.calls.lock().expect("lock").len(), 1);
        assert!(
            transport.calls.lock().expect("lock")[0].1 > 86,
            "aes128gcm body posted"
        );

        // 410 -> subscription cleaned up, delivery marked expired.
        let mut delivery = seed_delivery(&state, user_id, subscription.id).await;
        let transport = FakePushTransport {
            status: Ok(410),
            calls: Mutex::new(Vec::new()),
        };
        attempt_push_delivery(&state, &transport, &mut delivery)
            .await
            .expect("attempt");
        assert_eq!(s(&delivery.payload, "status"), Some("subscription_expired"));
        assert!(
            state
                .store
                .marketplace_entity(PUSH_SUBSCRIPTIONS, subscription.id)
                .await
                .expect("lookup")
                .is_none(),
            "expired subscription deleted"
        );

        // 500 -> retrying with backoff; unconfigured VAPID -> honest state.
        let subscription = seed_subscription(&state, user_id).await;
        let mut delivery = seed_delivery(&state, user_id, subscription.id).await;
        let transport = FakePushTransport {
            status: Ok(500),
            calls: Mutex::new(Vec::new()),
        };
        attempt_push_delivery(&state, &transport, &mut delivery)
            .await
            .expect("attempt");
        assert_eq!(s(&delivery.payload, "status"), Some("queued"));
        assert!(
            s(&delivery.payload, "nextAttemptAt").is_some(),
            "backoff scheduled"
        );

        let (plain_state, _store) = test_state();
        let mut delivery = seed_delivery(&plain_state, user_id, subscription.id).await;
        attempt_push_delivery(&plain_state, &transport, &mut delivery)
            .await
            .expect("attempt");
        assert_eq!(s(&delivery.payload, "status"), Some("not_configured"));
    }

    #[test]
    fn zalo_request_and_error_mapping() {
        let request = zalo_text_message_request("user-123", "Xin chào");
        assert_eq!(request["recipient"]["user_id"], json!("user-123"));
        assert_eq!(request["message"]["text"], json!("Xin chào"));
        let ok = classify_zalo_response(&json!({
            "error": 0, "message": "Success", "data": { "message_id": "m1" }
        }));
        assert!(
            ok.ok && ok.message_id.as_deref() == Some("m1"),
            "success mapping"
        );
        let token = classify_zalo_response(&json!({ "error": -201, "message": "Invalid" }));
        assert_eq!(token.category, "access_token_invalid_or_expired");
        assert!(!token.retryable, "token errors need a human");
        let unknown = classify_zalo_response(&json!({ "error": -9999, "message": "?" }));
        assert_eq!(unknown.category, "zalo_error");
        assert!(unknown.retryable, "unknown errors retry");
        assert_eq!(unknown.error_code, -9999, "raw code preserved");
    }

    struct FakeZaloTransport {
        response: Result<Value, String>,
        tokens: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl ZaloTransport for FakeZaloTransport {
        async fn send_message(
            &self,
            access_token: &str,
            _request: &Value,
        ) -> Result<Value, String> {
            self.tokens
                .lock()
                .expect("lock")
                .push(access_token.to_owned());
            self.response.clone()
        }
    }

    #[tokio::test]
    async fn zalo_job_states_with_fake_transport() {
        let (mut state, _store) = test_state();
        let org_id = Uuid::new_v4();
        let make_job = |state: &AppState| {
            let state = state.clone();
            async move {
                create_entity(
                    &state,
                    INTEGRATION_SYNC_JOBS,
                    Some(org_id),
                    json!({
                        "organizationId": org_id, "provider": "zalo_oa",
                        "action": "send_message", "status": "queued", "attempts": 0,
                        "config": { "recipientUserId": "u1", "text": "Chào bạn" },
                    }),
                )
                .await
                .expect("job")
            }
        };
        // No token anywhere -> not_configured, transport untouched.
        let mut job = make_job(&state).await;
        let transport = FakeZaloTransport {
            response: Ok(json!({ "error": 0 })),
            tokens: Mutex::new(Vec::new()),
        };
        attempt_zalo_job(&state, &transport, &mut job)
            .await
            .expect("attempt");
        assert_eq!(s(&job.payload, "status"), Some("not_configured"));
        assert!(
            transport.tokens.lock().expect("lock").is_empty(),
            "no fake send"
        );

        // Env token -> success flips verified.
        let mut config = AppConfig::for_tests();
        config.zalo_oa_access_token = Some("env-token".to_owned());
        state.config = Arc::new(config);
        let mut job = make_job(&state).await;
        let transport = FakeZaloTransport {
            response: Ok(json!({
                "error": 0, "message": "Success", "data": { "message_id": "m9" }
            })),
            tokens: Mutex::new(Vec::new()),
        };
        attempt_zalo_job(&state, &transport, &mut job)
            .await
            .expect("attempt");
        assert_eq!(s(&job.payload, "status"), Some("succeeded"));
        assert_eq!(s(&job.payload, "messageId"), Some("m9"));
        assert!(
            b(&job.payload, "verified"),
            "verified after real-shaped success"
        );
        assert_eq!(transport.tokens.lock().expect("lock")[0], "env-token");

        // Per-org credential wins over env; API error -> retrying.
        create_entity(
            &state,
            INTEGRATIONS,
            Some(org_id),
            json!({
                "organizationId": org_id, "provider": "zalo_oa",
                "status": "configured_unverified",
                "config": { "credential": "org-token" },
            }),
        )
        .await
        .expect("connection");
        let mut job = make_job(&state).await;
        let transport = FakeZaloTransport {
            response: Ok(json!({ "error": -32, "message": "rate limited" })),
            tokens: Mutex::new(Vec::new()),
        };
        attempt_zalo_job(&state, &transport, &mut job)
            .await
            .expect("attempt");
        assert_eq!(s(&job.payload, "status"), Some("retrying"));
        assert_eq!(transport.tokens.lock().expect("lock")[0], "org-token");
        assert!(
            s(&job.payload, "nextAttemptAt").is_some(),
            "backoff scheduled"
        );
        // Credential never echoes in views.
        let view = entity_view(&job);
        assert!(view.get("config").is_none(), "config stripped from view");
    }

    #[test]
    fn calendar_links_and_ical_hardening() {
        let booking = entity(
            BOOKINGS,
            Some(Uuid::new_v4()),
            json!({
                "vendorName": "Studio Ánh Dương, Quận 1",
                "status": "confirmed",
                "startsAt": "2027-05-01T02:00:00Z",
                "endsAt": "2027-05-01T05:00:00Z",
                "venueAddress": "12 Nguyễn Huệ; TP.HCM",
            }),
        );
        let links = calendar_links_for_booking(&booking).expect("links");
        let google = links["googleUrl"].as_str().expect("google url");
        assert!(google.contains("action=TEMPLATE"), "{google}");
        assert!(
            google.contains("20270501T020000Z/20270501T050000Z"),
            "{google}"
        );
        assert!(!google.contains(' '), "url-encoded: {google}");
        assert!(
            links["outlookUrl"]
                .as_str()
                .expect("outlook")
                .contains("addevent"),
            "outlook link"
        );
        let ics = build_ical(std::slice::from_ref(&booking), Utc::now());
        assert!(ics.contains("\r\n"), "CRLF line endings");
        assert!(ics.contains("DTSTAMP:"), "dtstamp present");
        assert!(ics.contains("DTEND:20270501T050000Z"), "dtend present");
        assert!(ics.contains("STATUS:CONFIRMED"), "status mapped");
        assert!(
            ics.contains("Studio Ánh Dương\\, Quận 1"),
            "comma escaped: {ics}"
        );
        assert!(ics.contains("12 Nguyễn Huệ\\; TP.HCM"), "semicolon escaped");
        for line in ics.split("\r\n") {
            assert!(line.len() <= 75, "folded line <= 75 octets: {line:?}");
        }
        // All-day + dateless bookings.
        let all_day = entity(
            BOOKINGS,
            None,
            json!({ "eventDate": "2027-06-15", "status": "pending" }),
        );
        let ics = build_ical(std::slice::from_ref(&all_day), Utc::now());
        assert!(ics.contains("DTSTART;VALUE=DATE:20270615"), "{ics}");
        assert!(ics.contains("DTEND;VALUE=DATE:20270616"), "{ics}");
        let dateless = entity(BOOKINGS, None, json!({ "status": "pending" }));
        let ics = build_ical(std::slice::from_ref(&dateless), Utc::now());
        assert!(
            !ics.contains("VEVENT"),
            "dateless booking skipped, not dated now"
        );
        assert!(
            calendar_links_for_booking(&dateless).is_none(),
            "no fake links"
        );
    }

    #[test]
    fn accounting_export_rows_csv_xml() {
        let org_id = Uuid::new_v4();
        let invoice = entity(
            INVOICES,
            Some(org_id),
            json!({
                "number": "HD-001", "kind": "vat_invoice", "status": "issued",
                "buyerName": "Nguyễn Văn A & B", "buyerTaxCode": "0312345678",
                "amountVnd": 55_000_000, "vatAmountVnd": 5_000_000,
                "bookingId": "b-1", "issuedAt": "2027-01-10T00:00:00Z",
            }),
        );
        let receivable = entity(
            RECEIVABLES,
            Some(org_id),
            json!({
                "label": "Đặt cọc", "kind": "deposit", "status": "paid",
                "reconciliationCode": "WH1234", "bookingId": "b-1",
                "payments": [{
                    "amountVnd": 10_000_000, "method": "bank_transfer",
                    "payerName": "Nguyễn, Văn A", "at": "2027-01-09T00:00:00Z",
                }],
            }),
        );
        let rows = accounting_rows(&[invoice], &[receivable]);
        assert_eq!(rows.len(), 2, "invoice + payment rows");
        assert_eq!(rows[0].doc_type, "receipt", "sorted by date");
        assert_eq!(rows[1].doc_type, "vat_invoice");
        assert_eq!(rows[1].vat_amount_vnd, 5_000_000);
        let csv = accounting_csv(&rows);
        assert!(csv.starts_with('\u{feff}'), "BOM for Excel");
        assert!(csv.contains("\"Nguyễn, Văn A\""), "csv quoting: {csv}");
        assert!(csv.contains("HD-001"), "invoice number");
        let xml = accounting_xml(&rows, org_id, Utc::now());
        assert!(xml.contains("Nguyễn Văn A &amp; B"), "xml escaping: {xml}");
        assert!(xml.contains("<amountVnd>55000000</amountVnd>"), "amount");
        assert!(xml.contains("generic-misa-style"), "honest format label");
    }

    #[test]
    fn domain_normalization_rules() {
        assert_eq!(
            normalize_domain("  Studio.Example.VN. ").expect("valid"),
            "studio.example.vn"
        );
        for bad in [
            "https://studio.example.vn",
            "studio.example.vn/path",
            "studio.example.vn:8443",
            "localhost",
            "-bad.example.vn",
            "bad..example.vn",
            "studio.123",
            "stu dio.example.vn",
        ] {
            assert!(normalize_domain(bad).is_err(), "reject {bad}");
        }
    }

    struct FakeResolver {
        records: Result<Vec<String>, String>,
    }

    #[async_trait]
    impl DnsTxtResolver for FakeResolver {
        async fn txt_records(&self, _name: &str) -> Result<Vec<String>, String> {
            self.records.clone()
        }
    }

    #[tokio::test]
    async fn domain_lifecycle_with_fake_resolver_and_tls_stub() {
        let (state, _store) = test_state();
        let org_id = Uuid::new_v4();
        let token = "wedding-hub-verify=abc123";
        let mut domain = create_entity(
            &state,
            CUSTOM_DOMAINS,
            Some(org_id),
            json!({
                "organizationId": org_id, "domain": "studio.example.vn",
                "status": "pending_dns", "verificationToken": token,
                "tlsStatus": "not_provisioned",
            }),
        )
        .await
        .expect("domain");
        // TXT missing -> stays pending_dns with reason (propagation).
        verify_domain_with(
            &state,
            &FakeResolver {
                records: Ok(vec!["other".to_owned()]),
            },
            &mut domain,
        )
        .await
        .expect("verify");
        assert_eq!(s(&domain.payload, "status"), Some("pending_dns"));
        assert!(
            s(&domain.payload, "failureReason").is_some(),
            "reason recorded"
        );
        // TLS before verification is refused.
        assert!(
            provision_domain_tls_with(&state, &AcmeStubProvisioner, &mut domain)
                .await
                .is_err(),
            "no TLS before DNS verification"
        );
        // TXT present -> verified.
        verify_domain_with(
            &state,
            &FakeResolver {
                records: Ok(vec![token.to_owned()]),
            },
            &mut domain,
        )
        .await
        .expect("verify");
        assert_eq!(s(&domain.payload, "status"), Some("verified"));
        assert!(s(&domain.payload, "dnsVerifiedAt").is_some(), "verified at");
        // ACME stub -> tls_pending with honest reason, never fake-active.
        provision_domain_tls_with(&state, &AcmeStubProvisioner, &mut domain)
            .await
            .expect("tls request");
        assert_eq!(s(&domain.payload, "status"), Some("tls_pending"));
        assert!(
            s(&domain.payload, "failureReason")
                .is_some_and(|reason| reason.contains("chưa được triển khai")),
            "stub reason recorded"
        );
        // Host resolution: preview (not live) until active.
        let resolved = resolve_host(&state, "studio.example.vn:443")
            .await
            .expect("resolve");
        assert_eq!(resolved["organizationId"], json!(org_id));
        assert_eq!(resolved["live"], json!(false));
        assert!(
            resolve_host(&state, "unknown.example.vn").await.is_err(),
            "unknown host 404"
        );
        // DoH response parsing.
        let records = parse_doh_txt_response(
            br#"{"Status":0,"Answer":[{"name":"x","type":16,"data":"\"wedding-hub-verify=abc123\""}]}"#,
        )
        .expect("doh parse");
        assert_eq!(records, vec![token.to_owned()]);
        assert!(
            parse_doh_txt_response(br#"{"Status":3}"#).is_err(),
            "NXDOMAIN errors"
        );
    }

    #[tokio::test]
    async fn hold_expiring_reminder_dedupes() {
        let (state, store) = test_state();
        let user_id = Uuid::new_v4();
        let org_id = Uuid::new_v4();
        create_entity(
            &state,
            "holds",
            Some(org_id),
            json!({
                "organizationId": org_id, "coupleUserId": user_id,
                "status": "active",
                "expiresAt": Utc::now() + Duration::minutes(30),
            }),
        )
        .await
        .expect("hold");
        let sent = crate::booking::run_hold_expiring_reminders(&state, Utc::now())
            .await
            .expect("run");
        assert_eq!(sent, 1, "urgent reminder sent");
        let notifications = store
            .notifications_of_user(user_id, 10)
            .await
            .expect("notifications");
        assert!(
            notifications
                .iter()
                .any(|n| n.event_type == "hold_expiring" && n.channel == "in_app"),
            "couple notified in-app"
        );
        let queued = store
            .queued_email_notifications(10)
            .await
            .expect("email outbox");
        assert!(
            queued
                .iter()
                .any(|n| n.event_type == "hold_expiring" && n.user_id == user_id),
            "email queued via outbox"
        );
        let again = crate::booking::run_hold_expiring_reminders(&state, Utc::now())
            .await
            .expect("rerun");
        assert_eq!(again, 0, "deduped on second scan");
    }

    // --- HTTP integration over the full app -------------------------------

    fn test_app() -> (Router, SharedStore) {
        let (state, store) = test_state();
        (build_app(state), store)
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

    async fn register(app: &Router, email: &str, phone: &str) -> (String, Uuid) {
        let (status, body) = call(
            app,
            "POST",
            "/api/v1/auth/register",
            None,
            Some(json!({
                "email": email, "phone": phone,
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

    #[tokio::test]
    async fn http_preferences_push_and_vapid_surface() {
        let (app, _store) = test_app();
        let (token, _user_id) = register(&app, "push101@example.com", "0930000101").await;
        // VAPID unconfigured is reported honestly.
        let (status, body) = call(&app, "GET", "/api/v1/push/vapid-public-key", None, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["configured"], json!(false));
        // Preferences round-trip (matrix + legacy toggle).
        let (status, body) = call(
            &app,
            "PUT",
            "/api/v1/me/notification-preferences",
            Some(&token),
            Some(json!({
                "channels": { "push": true },
                "categories": { "marketing": { "push": true }, "booking": { "email": false } },
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["categories"]["marketing"]["push"], json!(true));
        assert_eq!(body["data"]["categories"]["booking"]["email"], json!(false));
        let (status, body) = call(
            &app,
            "PATCH",
            "/api/v1/me/notification-preferences",
            Some(&token),
            Some(json!({ "emailEnabled": false })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["channels"]["email"], json!(false));
        let (status, _body) = call(
            &app,
            "PUT",
            "/api/v1/me/notification-preferences",
            Some(&token),
            Some(json!({ "categories": { "nope": { "push": true } } })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "unknown category rejected"
        );
        // Push subscription validation + dedupe by endpoint.
        let (public_key, _private) = generate_vapid_keypair();
        let subscription = json!({
            "endpoint": "https://push.example.vn/send/xyz",
            "keys": { "p256dh": public_key, "auth": encode_base64url(&[3_u8; 16]) },
        });
        for _ in 0..2 {
            let (status, body) = call(
                &app,
                "POST",
                "/api/v1/me/push-subscriptions",
                Some(&token),
                Some(subscription.clone()),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{body}");
        }
        let (status, body) = call(
            &app,
            "GET",
            "/api/v1/me/push-subscriptions",
            Some(&token),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            body["data"]["items"].as_array().expect("items").len(),
            1,
            "same endpoint deduped"
        );
        let (status, _body) = call(
            &app,
            "POST",
            "/api/v1/me/push-subscriptions",
            Some(&token),
            Some(json!({ "endpoint": "https://push.example.vn/x", "keys": {} })),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "missing keys rejected"
        );
        // Test push without VAPID records not_configured, never fakes sent.
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/me/push/test",
            Some(&token),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["configured"], json!(false));
        assert_eq!(
            body["data"]["deliveries"][0]["status"],
            json!("not_configured")
        );
    }

    #[tokio::test]
    async fn http_custom_domain_zalo_and_insurance_flow() {
        let (app, store) = test_app();
        let (owner, _owner_id) = register(&app, "owner108@example.com", "0930000108").await;
        let (admin, admin_id) = register(&app, "admin110@example.com", "0930000110").await;
        let mut admin_user = store
            .user_by_id(admin_id)
            .await
            .expect("lookup")
            .expect("admin exists");
        admin_user.platform_role = Some(ROLE_PLATFORM_ADMIN.to_owned());
        store.update_user(&admin_user).await.expect("promote");
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/organizations",
            Some(&owner),
            Some(json!({ "name": "Studio 108", "kind": "studio" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let org_id = body["data"]["organization"]["id"]
            .as_str()
            .or_else(|| body["data"]["id"].as_str())
            .expect("org id")
            .to_owned();

        // Custom domain claim + instructions; duplicate claim conflicts.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/custom-domains"),
            Some(&owner),
            Some(json!({ "domain": "Studio108.Example.VN" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["domain"], json!("studio108.example.vn"));
        assert_eq!(body["data"]["status"], json!("pending_dns"));
        assert_eq!(
            body["data"]["dnsInstructions"][0]["name"],
            json!("_wedding-hub-verify.studio108.example.vn")
        );
        let (status, _body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/custom-domains"),
            Some(&owner),
            Some(json!({ "domain": "studio108.example.vn" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "duplicate domain claim");

        // Zalo send without token -> job recorded not_configured.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/organizations/{org_id}/integrations/zalo/messages"),
            Some(&owner),
            Some(json!({ "recipientUserId": "zalo-user-1", "text": "Xin chào" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["status"], json!("not_configured"));
        assert!(
            body["data"].get("config").is_none(),
            "recipient/text not echoed"
        );

        // Insurance: unlicensed offer blocked, licensed -> pending_partner.
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/admin/partner-offers",
            Some(&admin),
            Some(json!({
                "kind": "insurance", "title": "Bảo hiểm tiệc cưới",
                "partnerName": "Chưa rõ", "licensedPartner": false,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let unlicensed_id = body["data"]["id"].as_str().expect("offer id").to_owned();
        let request_body = json!({
            "fullName": "Nguyễn Văn A", "phone": "0901234567",
            "eventDate": "2027-05-01", "consentToShareWithPartner": true,
        });
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/insurance/offers/{unlicensed_id}/quote-requests"),
            Some(&owner),
            Some(request_body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["error"]["code"], json!("PARTNER_NOT_LICENSED"));

        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/admin/partner-offers",
            Some(&admin),
            Some(json!({
                "kind": "insurance", "title": "Bảo hiểm sự kiện",
                "partnerName": "Đối tác được cấp phép (mẫu)", "licensedPartner": true,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let licensed_id = body["data"]["id"].as_str().expect("offer id").to_owned();
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/insurance/offers/{licensed_id}/quote-requests"),
            Some(&owner),
            Some(request_body),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["status"], json!("pending_partner"));
        assert_eq!(body["data"]["quote"], Value::Null, "no fabricated quote");
        assert!(
            body["data"]["disclosure"]
                .as_str()
                .is_some_and(|text| text.contains("không bán bảo hiểm")),
            "disclosure present"
        );
        let request_id = body["data"]["id"].as_str().expect("request id").to_owned();
        // Admin records the partner-issued policy; couple sees it.
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/admin/insurance/requests/{request_id}/policy"),
            Some(&admin),
            Some(json!({
                "policyNumber": "POL-2027-001", "insurerName": "Đối tác được cấp phép (mẫu)",
                "coverageStart": "2027-05-01", "coverageEnd": "2027-05-02",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["policyNumber"], json!("POL-2027-001"));
        let (status, body) = call(
            &app,
            "GET",
            "/api/v1/me/insurance/policies",
            Some(&owner),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["items"].as_array().expect("items").len(), 1);
    }
}
