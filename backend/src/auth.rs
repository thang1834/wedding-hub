//! Authentication & sessions (features #4, #5).
//!
//! Passwords are Argon2id hashes. Access tokens are short-lived HS256 JWTs;
//! refresh tokens are opaque random values stored only as SHA-256 hashes and
//! rotated on every use — presenting an already-rotated token is treated as
//! theft and revokes every session of the user. One-time tokens (email/phone
//! verification, password reset) follow the same hash-only storage rule and
//! are delivered through the notification layer, never in API responses.

use crate::config::AppConfig;
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::{OneTimeToken, RefreshToken, User};
use crate::notifications;
use crate::rbac::Principal;
use crate::routes::RequestId;
use crate::state::AppState;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Argon2, PasswordHash};
use axum::extract::{FromRequestParts, Path, State};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/refresh", post(refresh))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/logout-all", post(logout_all))
        .route("/api/v1/auth/verify-email", post(verify_email))
        .route("/api/v1/auth/verify-phone", post(verify_phone))
        .route("/api/v1/auth/forgot-password", post(forgot_password))
        .route("/api/v1/auth/reset-password", post(reset_password))
        .route("/api/v1/me", get(get_me).patch(patch_me))
        .route("/api/v1/me/sessions", get(list_sessions))
        .route("/api/v1/me/sessions/{id}", delete(delete_session))
}

// ---------------------------------------------------------------------------
// Token / password primitives
// ---------------------------------------------------------------------------

/// SHA-256 hex digest used to store opaque tokens at rest. Public so tests
/// can seed one-time tokens with a known plaintext.
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn random_token() -> String {
    let bytes: [u8; 32] = rand::random();
    let mut hex = String::with_capacity(64);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

pub fn hash_password(password: &str) -> ApiResult<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| ApiError::internal("hash password", &error))
}

fn verify_password(password: &str, password_hash: &str) -> bool {
    PasswordHash::new(password_hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

#[derive(Debug, Serialize, Deserialize)]
struct AccessClaims {
    sub: String,
    exp: i64,
    iat: i64,
}

pub fn issue_access_token(config: &AppConfig, user: &User) -> ApiResult<String> {
    let now = Utc::now().timestamp();
    let claims = AccessClaims {
        sub: user.id.to_string(),
        exp: now + config.jwt_access_ttl_seconds,
        iat: now,
    };
    let key = jsonwebtoken::EncodingKey::from_secret(config.jwt_secret.as_bytes())
        .map_err(|error| ApiError::internal("jwt encoding key", &error))?;
    jsonwebtoken::encode(&jsonwebtoken::Header::default(), &claims, &key)
        .map_err(|error| ApiError::internal("issue access token", &error))
}

fn decode_access_token(config: &AppConfig, token: &str) -> ApiResult<Uuid> {
    let key = jsonwebtoken::DecodingKey::from_secret(config.jwt_secret.as_bytes())
        .map_err(|_| ApiError::unauthenticated())?;
    let validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    let data = jsonwebtoken::decode::<AccessClaims>(token, &key, &validation)
        .map_err(|_| ApiError::unauthenticated())?;
    Uuid::parse_str(&data.claims.sub).map_err(|_| ApiError::unauthenticated())
}

// ---------------------------------------------------------------------------
// Auth extractor
// ---------------------------------------------------------------------------

/// Authenticated principal extracted from `Authorization: Bearer <jwt>`.
/// Memberships are loaded fresh from the store on every request so role
/// changes and revocations take effect immediately.
pub struct AuthUser(pub Principal);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(ApiError::unauthenticated)?;
        let user_id = decode_access_token(&state.config, token)?;
        let user = state
            .store
            .user_by_id(user_id)
            .await?
            .filter(|user| user.status == "active")
            .ok_or_else(ApiError::unauthenticated)?;
        let memberships = state
            .store
            .memberships_of_user(user.id)
            .await?
            .into_iter()
            .map(|membership| (membership.organization_id, membership.role))
            .collect();
        Ok(Self(Principal {
            user_id: user.id,
            platform_role: user.platform_role,
            memberships,
        }))
    }
}

// ---------------------------------------------------------------------------
// Validation helpers
// ---------------------------------------------------------------------------

fn normalize_email(raw: &str) -> String {
    raw.trim().to_lowercase()
}

fn normalize_phone(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(c, ' ' | '.' | '-' | '(' | ')'))
        .collect()
}

fn valid_email(email: &str) -> bool {
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
}

/// Vietnamese mobile/landline shape accepted at GĐ0: `0` + 9 digits.
fn valid_vn_phone(phone: &str) -> bool {
    phone.len() == 10 && phone.starts_with('0') && phone.chars().all(|c| c.is_ascii_digit())
}

fn validate_password(password: &str) -> ApiResult<()> {
    let strong = password.chars().count() >= 8
        && password.chars().any(char::is_alphabetic)
        && password.chars().any(|c| c.is_ascii_digit());
    if strong {
        Ok(())
    } else {
        Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "PASSWORD_WEAK",
            "Mật khẩu cần tối thiểu 8 ký tự, gồm cả chữ và số.",
        ))
    }
}

async fn rate_limit_auth(state: &AppState, action: &str, identifier: &str) -> ApiResult<()> {
    let key = format!("auth:{action}:{}", identifier.to_lowercase());
    let count = state.cache.incr_window(&key, 60).await?;
    if count > u64::from(state.config.rate_limit_auth_per_minute) {
        Err(ApiError::rate_limited())
    } else {
        Ok(())
    }
}

async fn user_by_identifier(state: &AppState, identifier: &str) -> ApiResult<Option<User>> {
    if identifier.contains('@') {
        state
            .store
            .user_by_email(&normalize_email(identifier))
            .await
    } else {
        state
            .store
            .user_by_phone(&normalize_phone(identifier))
            .await
    }
}

// ---------------------------------------------------------------------------
// Session issuing
// ---------------------------------------------------------------------------

async fn issue_refresh_token(
    state: &AppState,
    user_id: Uuid,
    device_label: &str,
) -> ApiResult<(String, RefreshToken)> {
    let plain = random_token();
    let now = Utc::now();
    let token = RefreshToken {
        id: Uuid::new_v4(),
        user_id,
        token_hash: hash_token(&plain),
        device_label: device_label.to_owned(),
        expires_at: now + Duration::seconds(state.config.jwt_refresh_ttl_seconds),
        revoked_at: None,
        replaced_by: None,
        created_at: now,
        last_used_at: None,
    };
    state.store.create_refresh_token(token.clone()).await?;
    Ok((plain, token))
}

fn token_pair_body(
    state: &AppState,
    user: &User,
    refresh_plain: &str,
) -> ApiResult<serde_json::Value> {
    Ok(json!({
        "user": user,
        "accessToken": issue_access_token(&state.config, user)?,
        "refreshToken": refresh_plain,
        "tokenType": "Bearer",
        "expiresIn": state.config.jwt_access_ttl_seconds,
    }))
}

async fn issue_pair(
    state: &AppState,
    user: &User,
    device_label: &str,
) -> ApiResult<serde_json::Value> {
    let (plain, _) = issue_refresh_token(state, user.id, device_label).await?;
    token_pair_body(state, user, &plain)
}

/// Create a one-time token and deliver it via notifications. Delivery failure
/// is logged, not fatal: the account/token already exist and the user can
/// request a new link.
async fn send_one_time_token(
    state: &AppState,
    user: &User,
    purpose: &str,
    event_type: &str,
    ttl: Duration,
) {
    let plain = random_token();
    let now = Utc::now();
    let token = OneTimeToken {
        id: Uuid::new_v4(),
        user_id: user.id,
        purpose: purpose.to_owned(),
        token_hash: hash_token(&plain),
        expires_at: now + ttl,
        used_at: None,
        created_at: now,
    };
    if let Err(error) = state.store.create_one_time_token(token).await {
        tracing::warn!(%error, purpose, "failed to store one-time token");
        return;
    }
    let expires_minutes = ttl.num_minutes().to_string();
    let vars: [(&str, &str); 3] = [
        ("token", plain.as_str()),
        ("name", &user.display_name),
        ("expiresMinutes", expires_minutes.as_str()),
    ];
    if let Err(error) = notifications::notify(state, user.id, None, event_type, &vars).await {
        tracing::warn!(%error, event_type, "failed to deliver one-time token notification");
    }
}

/// Consume a one-time token: single-use, expiry-checked. Returns the owner.
async fn consume_one_time_token(state: &AppState, purpose: &str, plain: &str) -> ApiResult<Uuid> {
    let invalid = || {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "TOKEN_INVALID",
            "Liên kết không hợp lệ hoặc đã được sử dụng.",
        )
    };
    let mut token = state
        .store
        .one_time_token_by_hash(purpose, &hash_token(plain.trim()))
        .await?
        .ok_or_else(invalid)?;
    if token.used_at.is_some() {
        return Err(invalid());
    }
    if token.expires_at <= Utc::now() {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "TOKEN_EXPIRED",
            "Liên kết đã hết hạn, vui lòng yêu cầu liên kết mới.",
        ));
    }
    token.used_at = Some(Utc::now());
    state.store.update_one_time_token(&token).await?;
    Ok(token.user_id)
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterRequest {
    email: Option<String>,
    phone: Option<String>,
    password: String,
    display_name: String,
    device_label: Option<String>,
}

async fn register(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<RegisterRequest>,
) -> ApiResult<Response> {
    let email = body
        .email
        .as_deref()
        .map(normalize_email)
        .filter(|value| !value.is_empty());
    let phone = body
        .phone
        .as_deref()
        .map(normalize_phone)
        .filter(|value| !value.is_empty());
    let identifier = email.clone().or_else(|| phone.clone()).ok_or_else(|| {
        ApiError::validation(
            "email",
            "IDENTIFIER_REQUIRED",
            "Cần email hoặc số điện thoại để đăng ký.",
        )
    })?;
    rate_limit_auth(&state, "register", &identifier).await?;

    if let Some(email) = &email {
        if !valid_email(email) {
            return Err(ApiError::validation(
                "email",
                "EMAIL_INVALID",
                "Email chưa đúng định dạng.",
            ));
        }
    }
    if let Some(phone) = &phone {
        if !valid_vn_phone(phone) {
            return Err(ApiError::validation(
                "phone",
                "PHONE_INVALID",
                "Số điện thoại cần gồm 10 số và bắt đầu bằng 0.",
            ));
        }
    }
    let display_name = body.display_name.trim().to_owned();
    if display_name.is_empty() {
        return Err(ApiError::validation(
            "displayName",
            "REQUIRED",
            "Vui lòng nhập tên hiển thị.",
        ));
    }
    validate_password(&body.password)?;

    let user = User {
        id: Uuid::new_v4(),
        email: email.clone(),
        phone: phone.clone(),
        password_hash: hash_password(&body.password)?,
        display_name,
        email_verified_at: None,
        phone_verified_at: None,
        platform_role: None,
        status: "active".to_owned(),
        created_at: Utc::now(),
    };
    let user = state.store.create_user(user).await?;

    if email.is_some() {
        send_one_time_token(
            &state,
            &user,
            "email_verify",
            "email_verify",
            Duration::hours(24),
        )
        .await;
    }
    if phone.is_some() {
        send_one_time_token(
            &state,
            &user,
            "phone_verify",
            "phone_verify",
            Duration::hours(24),
        )
        .await;
    }

    let device = body.device_label.as_deref().unwrap_or("Thiết bị đăng ký");
    let pair = issue_pair(&state, &user, device).await?;
    Ok(created(&request_id.0, pair))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginRequest {
    identifier: String,
    password: String,
    device_label: Option<String>,
}

async fn login(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<LoginRequest>,
) -> ApiResult<Response> {
    rate_limit_auth(&state, "login", body.identifier.trim()).await?;
    let user = user_by_identifier(&state, body.identifier.trim())
        .await?
        .filter(|user| user.status == "active")
        .ok_or_else(ApiError::invalid_credentials)?;
    if !verify_password(&body.password, &user.password_hash) {
        return Err(ApiError::invalid_credentials());
    }
    let device = body
        .device_label
        .as_deref()
        .unwrap_or("Thiết bị chưa đặt tên");
    let pair = issue_pair(&state, &user, device).await?;
    Ok(ok(&request_id.0, pair))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshRequest {
    refresh_token: String,
}

async fn refresh(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<RefreshRequest>,
) -> ApiResult<Response> {
    let mut old = state
        .store
        .refresh_token_by_hash(&hash_token(body.refresh_token.trim()))
        .await?
        .ok_or_else(ApiError::unauthenticated)?;
    if old.revoked_at.is_some() {
        if old.replaced_by.is_some() {
            // An already-rotated token was presented again: assume theft and
            // revoke every session belonging to the user.
            state.store.revoke_all_refresh_tokens(old.user_id).await?;
            return Err(ApiError::new(
                StatusCode::UNAUTHORIZED,
                "REFRESH_TOKEN_REUSED",
                "Phiên đăng nhập có dấu hiệu bất thường, vui lòng đăng nhập lại.",
            ));
        }
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "SESSION_REVOKED",
            "Phiên đăng nhập đã bị thu hồi, vui lòng đăng nhập lại.",
        ));
    }
    if old.expires_at <= Utc::now() {
        return Err(ApiError::unauthenticated());
    }
    let user = state
        .store
        .user_by_id(old.user_id)
        .await?
        .filter(|user| user.status == "active")
        .ok_or_else(ApiError::unauthenticated)?;

    let (plain, new_token) =
        issue_refresh_token(&state, user.id, &old.device_label.clone()).await?;
    old.revoked_at = Some(Utc::now());
    old.last_used_at = Some(Utc::now());
    old.replaced_by = Some(new_token.id);
    state.store.update_refresh_token(&old).await?;

    Ok(ok(&request_id.0, token_pair_body(&state, &user, &plain)?))
}

async fn logout(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<RefreshRequest>,
) -> ApiResult<Response> {
    if let Some(mut token) = state
        .store
        .refresh_token_by_hash(&hash_token(body.refresh_token.trim()))
        .await?
    {
        if token.revoked_at.is_none() {
            token.revoked_at = Some(Utc::now());
            state.store.update_refresh_token(&token).await?;
        }
    }
    Ok(ok(&request_id.0, json!({ "revoked": true })))
}

async fn logout_all(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    state
        .store
        .revoke_all_refresh_tokens(principal.user_id)
        .await?;
    Ok(ok(&request_id.0, json!({ "revoked": true })))
}

#[derive(Debug, Deserialize)]
struct TokenRequest {
    token: String,
}

async fn verify_email(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<TokenRequest>,
) -> ApiResult<Response> {
    let user_id = consume_one_time_token(&state, "email_verify", &body.token).await?;
    let mut user = state
        .store
        .user_by_id(user_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    user.email_verified_at = Some(Utc::now());
    state.store.update_user(&user).await?;
    Ok(ok(&request_id.0, json!({ "user": user })))
}

async fn verify_phone(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<TokenRequest>,
) -> ApiResult<Response> {
    let user_id = consume_one_time_token(&state, "phone_verify", &body.token).await?;
    let mut user = state
        .store
        .user_by_id(user_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    user.phone_verified_at = Some(Utc::now());
    state.store.update_user(&user).await?;
    Ok(ok(&request_id.0, json!({ "user": user })))
}

#[derive(Debug, Deserialize)]
struct ForgotPasswordRequest {
    identifier: String,
}

async fn forgot_password(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<ForgotPasswordRequest>,
) -> ApiResult<Response> {
    rate_limit_auth(&state, "forgot-password", body.identifier.trim()).await?;
    // Always answer generically so the endpoint cannot enumerate accounts.
    if let Some(user) = user_by_identifier(&state, body.identifier.trim()).await? {
        if user.status == "active" {
            send_one_time_token(
                &state,
                &user,
                "password_reset",
                "password_reset",
                Duration::hours(1),
            )
            .await;
        }
    }
    Ok(ok(
        &request_id.0,
        json!({ "sent": true, "message": "Nếu tài khoản tồn tại, liên kết đặt lại mật khẩu đã được gửi." }),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetPasswordRequest {
    token: String,
    new_password: String,
}

async fn reset_password(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<ResetPasswordRequest>,
) -> ApiResult<Response> {
    validate_password(&body.new_password)?;
    let user_id = consume_one_time_token(&state, "password_reset", &body.token).await?;
    let mut user = state
        .store
        .user_by_id(user_id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    user.password_hash = hash_password(&body.new_password)?;
    state.store.update_user(&user).await?;
    state.store.revoke_all_refresh_tokens(user.id).await?;
    Ok(ok(&request_id.0, json!({ "reset": true })))
}

// ---------------------------------------------------------------------------
// /me
// ---------------------------------------------------------------------------

async fn load_me(state: &AppState, user_id: Uuid) -> ApiResult<serde_json::Value> {
    let user = state
        .store
        .user_by_id(user_id)
        .await?
        .ok_or_else(ApiError::unauthenticated)?;
    let memberships: Vec<serde_json::Value> = state
        .store
        .memberships_of_user(user_id)
        .await?
        .into_iter()
        .map(|membership| {
            json!({
                "id": membership.id,
                "organizationId": membership.organization_id,
                "role": membership.role,
                "branchId": membership.branch_id,
                "status": membership.status,
            })
        })
        .collect();
    Ok(json!({ "user": user, "memberships": memberships }))
}

async fn get_me(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(&request_id.0, load_me(&state, principal.user_id).await?))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PatchMeRequest {
    display_name: Option<String>,
}

async fn patch_me(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Json(body): Json<PatchMeRequest>,
) -> ApiResult<Response> {
    if let Some(display_name) = body.display_name {
        let display_name = display_name.trim().to_owned();
        if display_name.is_empty() {
            return Err(ApiError::validation(
                "displayName",
                "REQUIRED",
                "Vui lòng nhập tên hiển thị.",
            ));
        }
        let mut user = state
            .store
            .user_by_id(principal.user_id)
            .await?
            .ok_or_else(ApiError::unauthenticated)?;
        user.display_name = display_name;
        state.store.update_user(&user).await?;
    }
    Ok(ok(&request_id.0, load_me(&state, principal.user_id).await?))
}

async fn list_sessions(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    let sessions: Vec<serde_json::Value> = state
        .store
        .refresh_tokens_for_user(principal.user_id)
        .await?
        .into_iter()
        .map(|token| {
            json!({
                "id": token.id,
                "deviceLabel": token.device_label,
                "createdAt": token.created_at,
                "lastUsedAt": token.last_used_at,
                "expiresAt": token.expires_at,
                "revoked": token.revoked_at.is_some(),
                "current": false,
            })
        })
        .collect();
    Ok(ok(&request_id.0, json!({ "sessions": sessions })))
}

async fn delete_session(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Extension(request_id): Extension<RequestId>,
    Path(session_id): Path<Uuid>,
) -> ApiResult<Response> {
    let mut token = state
        .store
        .refresh_tokens_for_user(principal.user_id)
        .await?
        .into_iter()
        .find(|token| token.id == session_id)
        .ok_or_else(ApiError::not_found)?;
    if token.revoked_at.is_none() {
        token.revoked_at = Some(Utc::now());
        state.store.update_refresh_token(&token).await?;
    }
    Ok(ok(&request_id.0, json!({ "revoked": true })))
}
