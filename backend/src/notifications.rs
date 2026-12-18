//! Notifications (feature #10): in-app + email outbox.
//!
//! Templates live in code (mirrored into `notification_templates` by
//! migration 0002) with `{{var}}` substitution. `notify` writes an in-app
//! notification (immediately `sent`) and queues an email row. A background
//! worker drains the email outbox every 5 seconds.
//!
//! Email delivery goes through the [`EmailTransport`] trait: a real SMTP
//! transport (lettre) when `SMTP_*` is fully configured, otherwise a
//! development log transport that logs only the notification id / event /
//! user id (never the body, which may contain a verification token) and
//! marks the row sent. Failed sends retry with exponential backoff
//! (`attempts` / `next_attempt_at` / `last_error`, migration 0007) up to
//! [`MAX_ATTEMPTS`] attempts, then the row is `failed`.
//!
//! Zalo OA sending lives in `platform_ext` (#103, sync jobs + retry,
//! `configured_unverified` until a real OA token proves a send); the
//! [`ChannelAdapter`] placeholders below remain for the notification
//! channel interface. SMS is not wired. `notify` honours per-user
//! notification preferences (#101) and queues Web Push deliveries.

use crate::audit;
use crate::auth::AuthUser;
use crate::config::{SmtpConfig, SmtpTls};
use crate::error::{ok, ApiError, ApiResult};
use crate::models::Notification;
use crate::state::AppState;
use async_trait::async_trait;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use uuid::Uuid;

/// Maximum email delivery attempts before a queued row becomes `failed`.
pub const MAX_ATTEMPTS: i32 = 5;

/// (title template, body template) per event type. Vietnamese, user-facing.
fn templates() -> &'static HashMap<&'static str, (&'static str, &'static str)> {
    static TEMPLATES: OnceLock<HashMap<&'static str, (&'static str, &'static str)>> =
        OnceLock::new();
    TEMPLATES.get_or_init(|| {
        HashMap::from([
            (
                "email_verify",
                (
                    "Xác minh email của bạn",
                    "Xin chào {{name}}, mã xác minh email của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút.",
                ),
            ),
            (
                "phone_verify",
                (
                    "Xác minh số điện thoại",
                    "Xin chào {{name}}, mã xác minh số điện thoại của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút.",
                ),
            ),
            (
                "password_reset",
                (
                    "Đặt lại mật khẩu",
                    "Xin chào {{name}}, mã đặt lại mật khẩu của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút. Nếu bạn không yêu cầu, hãy bỏ qua thông báo này.",
                ),
            ),
            (
                "planning_reminder",
                (
                    "Nhắc việc cưới: {{title}}",
                    "Việc \"{{title}}\" đến hạn {{dueDate}}. Mở Wedding Hub để xem chi tiết và cập nhật tiến độ.",
                ),
            ),
            (
                "project_member_invited",
                (
                    "Bạn được mời vào hồ sơ cưới {{projectTitle}}",
                    "Xin chào {{name}}, bạn vừa được thêm vào hồ sơ cưới {{projectTitle}} với vai trò {{role}}.",
                ),
            ),
            (
                "quote_request_received",
                (
                    "Bạn có yêu cầu báo giá mới",
                    "Một cặp đôi vừa gửi yêu cầu báo giá {{category}} cho ngày {{eventDate}}. Mở Wedding Hub để xem và phản hồi.",
                ),
            ),
            (
                "quote_received",
                (
                    "Bạn nhận được báo giá mới",
                    "{{vendorName}} vừa gửi báo giá cho yêu cầu của bạn. Mở Wedding Hub để so sánh.",
                ),
            ),
            (
                "message_received",
                (
                    "Bạn có tin nhắn mới",
                    "{{senderName}} vừa nhắn tin cho bạn trên Wedding Hub.",
                ),
            ),
            (
                "hold_created",
                (
                    "Lịch đã được giữ tạm",
                    "{{detail}}",
                ),
            ),
            (
                "hold_expiring",
                (
                    "Lịch giữ tạm sắp hết hạn",
                    "{{detail}}",
                ),
            ),
            (
                "hold_expired",
                (
                    "Lịch giữ tạm đã hết hạn",
                    "{{detail}}",
                ),
            ),
            (
                "booking_created",
                (
                    "Có booking mới",
                    "{{detail}}",
                ),
            ),
            (
                "booking_confirmed",
                (
                    "Booking đã được xác nhận",
                    "{{detail}}",
                ),
            ),
            (
                "booking_cancelled",
                (
                    "Booking đã bị hủy",
                    "{{detail}}",
                ),
            ),
            (
                "deposit_due",
                (
                    "Nhắc hạn đặt cọc",
                    "{{detail}}",
                ),
            ),
            (
                "payment_overdue",
                (
                    "Khoản thanh toán đã quá hạn",
                    "{{detail}}",
                ),
            ),
            (
                "payment_received",
                (
                    "Đã nhận thanh toán",
                    "{{detail}}",
                ),
            ),
            (
                "contract_sent",
                (
                    "Hợp đồng đã được gửi để ký",
                    "{{detail}}",
                ),
            ),
            (
                "contract_signed",
                (
                    "Hợp đồng đã được ký",
                    "{{detail}}",
                ),
            ),
            (
                "contract_otp",
                (
                    "Mã OTP ký hợp đồng",
                    "Mã OTP ký hợp đồng của bạn là {{token}}. Mã có hiệu lực trong 10 phút. Không chia sẻ mã này cho bất kỳ ai.",
                ),
            ),
            (
                "waitlist_slot_free",
                (
                    "Đã có lịch trống bạn đang chờ",
                    "{{detail}}",
                ),
            ),
            (
                "refund_approved",
                (
                    "Yêu cầu hoàn tiền đã được duyệt",
                    "{{detail}}",
                ),
            ),
            (
                "refund_paid",
                (
                    "Tiền hoàn đã được chuyển",
                    "{{detail}}",
                ),
            ),
            (
                "dispute_opened",
                (
                    "Có tranh chấp booking mới",
                    "{{detail}}",
                ),
            ),
            (
                "insurance_policy_issued",
                (
                    "Hợp đồng bảo hiểm đã được cấp",
                    "{{detail}}",
                ),
            ),
            (
                "member_invited",
                (
                    "Bạn được mời vào {{organizationName}}",
                    "Xin chào {{name}}, bạn vừa được thêm vào tổ chức {{organizationName}} với vai trò {{role}}.",
                ),
            ),
        ])
    })
}

/// Render a template by substituting `{{var}}` placeholders. Unknown
/// placeholders are left untouched so a missing variable is visible.
pub fn render(template: &str, vars: &[(&str, &str)]) -> String {
    let mut rendered = template.to_owned();
    for (name, value) in vars {
        rendered = rendered.replace(&format!("{{{{{name}}}}}"), value);
    }
    rendered
}

fn render_event(event_type: &str, vars: &[(&str, &str)]) -> (String, String) {
    match templates().get(event_type) {
        Some((title, body)) => (render(title, vars), render(body, vars)),
        None => (
            "Thông báo mới".to_owned(),
            format!("Bạn có một thông báo mới ({event_type})."),
        ),
    }
}

/// Create in-app (sent) + email (queued) notifications for one event,
/// honouring the user's channel/category preferences (#101), and queue
/// Web Push deliveries for registered subscriptions. Preference lookup
/// failure falls back to sending (never lose security mail silently).
pub async fn notify(
    state: &AppState,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    event_type: &str,
    vars: &[(&str, &str)],
) -> ApiResult<()> {
    let (title, body) = render_event(event_type, vars);
    let now = Utc::now();
    let category = crate::platform_ext::category_of_event(event_type);
    let preferences = crate::platform_ext::preferences_for(state, user_id)
        .await
        .ok();
    let allows = |channel: &str| {
        preferences
            .as_ref()
            .is_none_or(|prefs| crate::platform_ext::preference_allows(prefs, channel, category))
    };
    for (channel, status, sent_at) in [("in_app", "sent", Some(now)), ("email", "queued", None)] {
        if !allows(channel) {
            continue;
        }
        state
            .store
            .create_notification(Notification {
                id: Uuid::new_v4(),
                user_id,
                organization_id,
                channel: channel.to_owned(),
                event_type: event_type.to_owned(),
                title: title.clone(),
                body: body.clone(),
                status: status.to_owned(),
                created_at: now,
                sent_at,
                attempts: 0,
                next_attempt_at: None,
                last_error: None,
            })
            .await?;
    }
    crate::platform_ext::enqueue_push_for_event(state, user_id, event_type, &title, &body).await;
    Ok(())
}

/// One outbound email, fully rendered. `notification_id` / `user_id` /
/// `event_type` ride along for logging; they are never put on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailMessage {
    pub notification_id: Uuid,
    pub user_id: Uuid,
    pub event_type: String,
    pub from_email: String,
    pub from_name: Option<String>,
    pub to_email: String,
    pub to_name: Option<String>,
    pub subject: String,
    pub body: String,
}

/// Delivery backend for the email outbox. Implementations must not log the
/// message body (it may contain verification tokens).
#[async_trait]
pub trait EmailTransport: Send + Sync {
    fn name(&self) -> &'static str;
    async fn send(&self, message: &EmailMessage) -> Result<(), String>;
}

/// Strip CR/LF and other control characters from a header value so user
/// input rendered into a title or display name cannot inject extra headers.
fn sanitize_header(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn validate_email_address(value: &str, what: &str) -> Result<String, String> {
    let trimmed = value.trim();
    let mut parts = trimmed.split('@');
    let valid = matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(local), Some(domain), None)
            if !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
    ) && !trimmed
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | ','));
    if valid {
        Ok(trimmed.to_owned())
    } else {
        Err(format!("invalid {what} email address"))
    }
}

/// Build the outbound message for one queued notification. Header values
/// (subject, display names) are sanitized against header injection; the
/// body is passed through untouched. Errors are permanent (bad address),
/// so the caller marks the row `failed` instead of retrying.
pub fn build_email_message(
    notification: &Notification,
    recipient_email: &str,
    recipient_name: Option<&str>,
    from_email: &str,
    from_name: Option<&str>,
) -> Result<EmailMessage, String> {
    let subject = sanitize_header(&notification.title);
    Ok(EmailMessage {
        notification_id: notification.id,
        user_id: notification.user_id,
        event_type: notification.event_type.clone(),
        from_email: validate_email_address(from_email, "sender")?,
        from_name: from_name.map(sanitize_header).filter(|n| !n.is_empty()),
        to_email: validate_email_address(recipient_email, "recipient")?,
        to_name: recipient_name
            .map(sanitize_header)
            .filter(|n| !n.is_empty()),
        subject: if subject.is_empty() {
            "Thông báo mới".to_owned()
        } else {
            subject
        },
        body: notification.body.clone(),
    })
}

/// Keep a stored/logged error single-line and bounded.
fn truncate_error(error: &str) -> String {
    let single_line: String = error
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = single_line.trim();
    if trimmed.chars().count() > 500 {
        trimmed.chars().take(500).collect()
    } else {
        trimmed.to_owned()
    }
}

/// Real SMTP transport via lettre (rustls). Unverified against a live
/// server until real `SMTP_*` credentials are provided.
pub struct SmtpTransport {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(config: &SmtpConfig) -> Result<Self, String> {
        let builder = match config.tls {
            SmtpTls::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
                .map_err(|e| format!("invalid SMTP host for STARTTLS: {e}"))?,
            SmtpTls::Implicit => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
                .map_err(|e| format!("invalid SMTP host for implicit TLS: {e}"))?,
            // Explicit operator choice (trusted local relay only).
            SmtpTls::None => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host),
        };
        let mailer = builder
            .port(config.port)
            .credentials(Credentials::new(
                config.username.clone(),
                config.password.clone(),
            ))
            .timeout(Some(Duration::from_secs(30)))
            .build();
        Ok(Self { mailer })
    }

    fn to_lettre_message(message: &EmailMessage) -> Result<Message, String> {
        let from_address: Address = message
            .from_email
            .parse()
            .map_err(|_| "invalid sender email address".to_owned())?;
        let to_address: Address = message
            .to_email
            .parse()
            .map_err(|_| "invalid recipient email address".to_owned())?;
        Message::builder()
            .from(Mailbox::new(message.from_name.clone(), from_address))
            .to(Mailbox::new(message.to_name.clone(), to_address))
            .subject(message.subject.clone())
            .header(ContentType::TEXT_PLAIN)
            .body(message.body.clone())
            .map_err(|e| truncate_error(&format!("build email message: {e}")))
    }
}

#[async_trait]
impl EmailTransport for SmtpTransport {
    fn name(&self) -> &'static str {
        "smtp"
    }

    async fn send(&self, message: &EmailMessage) -> Result<(), String> {
        let lettre_message = Self::to_lettre_message(message)?;
        self.mailer
            .send(lettre_message)
            .await
            .map(|_response| ())
            .map_err(|e| truncate_error(&format!("smtp send: {e}")))
    }
}

/// Development fallback when SMTP is unconfigured: logs ids only (never
/// the body or recipient address) and reports success so the outbox drains.
pub struct LogTransport;

#[async_trait]
impl EmailTransport for LogTransport {
    fn name(&self) -> &'static str {
        "log"
    }

    async fn send(&self, message: &EmailMessage) -> Result<(), String> {
        tracing::info!(
            notification_id = %message.notification_id,
            user_id = %message.user_id,
            event_type = %message.event_type,
            "email outbox (log transport): would send email"
        );
        Ok(())
    }
}

/// Placeholder adapter interface for non-email channels (Zalo OA, SMS).
/// Unverified: no provider is wired and `send` never fakes a delivery —
/// it always reports not-configured. Config placeholders live in
/// `.env.example` (`ZALO_OA_ACCESS_TOKEN`, `SMS_PROVIDER`, `SMS_API_KEY`).
#[async_trait]
pub trait ChannelAdapter: Send + Sync {
    fn channel(&self) -> &'static str;
    async fn send(&self, _notification: &Notification) -> Result<(), String> {
        Err(format!(
            "{} channel is not configured (unverified placeholder)",
            self.channel()
        ))
    }
}

/// Zalo OA placeholder — see [`ChannelAdapter`].
pub struct ZaloAdapter;

impl ChannelAdapter for ZaloAdapter {
    fn channel(&self) -> &'static str {
        "zalo"
    }
}

/// SMS placeholder — see [`ChannelAdapter`].
pub struct SmsAdapter;

impl ChannelAdapter for SmsAdapter {
    fn channel(&self) -> &'static str {
        "sms"
    }
}

/// Exponential backoff after `attempts` failed attempts: 30s, 60s, 120s,
/// 240s, capped at 1 hour.
fn backoff_delay(attempts: i32) -> chrono::Duration {
    let exponent = u32::try_from(attempts.max(1) - 1).unwrap_or(0).min(7);
    chrono::Duration::seconds((30_i64 << exponent).min(3600))
}

/// Record a transient delivery failure: stay `queued` with a future
/// `next_attempt_at`, or become `failed` once attempts are exhausted.
fn apply_failure(notification: &mut Notification, error: &str, now: DateTime<Utc>) {
    notification.attempts += 1;
    notification.last_error = Some(truncate_error(error));
    if notification.attempts >= MAX_ATTEMPTS {
        "failed".clone_into(&mut notification.status);
        notification.next_attempt_at = None;
    } else {
        "queued".clone_into(&mut notification.status);
        notification.next_attempt_at = Some(now + backoff_delay(notification.attempts));
    }
}

/// Record a permanent failure (no recipient email, invalid address):
/// retrying cannot help, so the row is `failed` immediately.
fn apply_permanent_failure(notification: &mut Notification, error: &str) {
    notification.attempts += 1;
    notification.last_error = Some(truncate_error(error));
    "failed".clone_into(&mut notification.status);
    notification.next_attempt_at = None;
}

/// Attempt one delivery and return the updated row. `recipient` is
/// `(email, display_name)`; `None` (unknown user / no email on file) is a
/// permanent failure. Pure apart from the transport call, so tests can
/// drive it with a fake transport.
async fn attempt_delivery(
    transport: &dyn EmailTransport,
    notification: &Notification,
    recipient: Option<(&str, Option<&str>)>,
    from_email: &str,
    from_name: Option<&str>,
    now: DateTime<Utc>,
) -> Notification {
    let mut updated = notification.clone();
    let Some((recipient_email, recipient_name)) = recipient else {
        apply_permanent_failure(&mut updated, "recipient user has no email address");
        return updated;
    };
    let message = match build_email_message(
        notification,
        recipient_email,
        recipient_name,
        from_email,
        from_name,
    ) {
        Ok(message) => message,
        Err(error) => {
            apply_permanent_failure(&mut updated, &error);
            return updated;
        }
    };
    match transport.send(&message).await {
        Ok(()) => {
            updated.attempts += 1;
            "sent".clone_into(&mut updated.status);
            updated.sent_at = Some(now);
            updated.next_attempt_at = None;
            updated.last_error = None;
        }
        Err(error) => apply_failure(&mut updated, &error, now),
    }
    updated
}

/// Pick the transport from config: real SMTP when configured, log
/// transport otherwise. A configured-but-unbuildable SMTP transport is an
/// error — queued rows must stay queued, never silently "sent" via log.
fn transport_from_config(
    config: &crate::config::AppConfig,
) -> Result<Arc<dyn EmailTransport>, String> {
    match &config.smtp {
        Some(smtp) => Ok(Arc::new(SmtpTransport::new(smtp)?)),
        None => Ok(Arc::new(LogTransport)),
    }
}

/// Drain the email outbox forever, honouring `next_attempt_at` (the store
/// only returns due rows). Never logs the notification body.
pub fn spawn_worker(state: AppState) {
    let transport = match transport_from_config(&state.config) {
        Ok(transport) => transport,
        Err(error) => {
            tracing::error!(
                %error,
                "SMTP transport could not be built; email outbox worker not started, \
                 queued rows stay queued"
            );
            return;
        }
    };
    let (from_email, from_name) = match &state.config.smtp {
        Some(smtp) => (smtp.from_email.clone(), smtp.from_name.clone()),
        None => (state.config.smtp_from_email.clone(), None),
    };
    tracing::info!(transport = transport.name(), "email outbox worker started");
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(5));
        loop {
            ticker.tick().await;
            match state.store.queued_email_notifications(20).await {
                Ok(queued) => {
                    for notification in queued {
                        let recipient = match state.store.user_by_id(notification.user_id).await {
                            Ok(user) => user.and_then(|user| {
                                user.email.map(|email| (email, Some(user.display_name)))
                            }),
                            Err(error) => {
                                // Transient store failure: retry with backoff.
                                let mut updated = notification.clone();
                                apply_failure(
                                    &mut updated,
                                    &format!("recipient lookup failed: {error}"),
                                    Utc::now(),
                                );
                                if let Err(error) = state.store.update_notification(&updated).await
                                {
                                    tracing::warn!(
                                        %error,
                                        notification_id = %updated.id,
                                        "failed to record email retry state"
                                    );
                                }
                                continue;
                            }
                        };
                        let updated = attempt_delivery(
                            transport.as_ref(),
                            &notification,
                            recipient
                                .as_ref()
                                .map(|(email, name)| (email.as_str(), name.as_deref())),
                            &from_email,
                            from_name.as_deref(),
                            Utc::now(),
                        )
                        .await;
                        if updated.status == "failed" {
                            tracing::warn!(
                                notification_id = %updated.id,
                                user_id = %updated.user_id,
                                event_type = %updated.event_type,
                                attempts = updated.attempts,
                                last_error = updated.last_error.as_deref().unwrap_or_default(),
                                "email notification failed permanently"
                            );
                        }
                        if let Err(error) = state.store.update_notification(&updated).await {
                            tracing::warn!(
                                %error,
                                notification_id = %updated.id,
                                "failed to update email notification after delivery attempt"
                            );
                        }
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "email outbox poll failed");
                }
            }
        }
    });
}

pub fn router() -> Router<AppState> {
    // routes.rs merges media + notifications only, so the audit router is
    // merged here to keep GET /organizations/{id}/audit-logs reachable.
    Router::new()
        .route("/api/v1/me/notifications", get(list_notifications))
        .route(
            "/api/v1/me/notifications/{id}/read",
            patch(mark_notification_read),
        )
        .route(
            "/api/v1/me/notification-preferences",
            patch(update_preferences),
        )
        .merge(audit::router())
}

async fn list_notifications(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let items = state
        .store
        .notifications_of_user(principal.user_id, 100)
        .await?;
    Ok(ok(&audit::request_id(&headers), items))
}

async fn mark_notification_read(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    // Only the owner's own in-app notifications are visible here; anything
    // else is a 404 so existence is not leaked across users.
    let items = state
        .store
        .notifications_of_user(principal.user_id, 500)
        .await?;
    let mut notification = items
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(ApiError::not_found)?;
    "read".clone_into(&mut notification.status);
    state.store.update_notification(&notification).await?;
    Ok(ok(&audit::request_id(&headers), notification))
}

/// Preferences are durable now (#101, `notification_preferences`
/// table via `platform_ext`): channel x category matrix, with the
/// legacy flat `emailEnabled` / `inAppEnabled` toggles still accepted.
/// GET/PUT live in `platform_ext::router`; this PATCH is the GĐ0 path.
async fn update_preferences(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<Response> {
    let preferences =
        crate::platform_ext::update_preferences(&state, principal.user_id, &body).await?;
    Ok(ok(&audit::request_id(&headers), preferences))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_substitutes_known_vars_and_keeps_unknown() {
        let rendered = render(
            "Xin chào {{name}}, mã {{token}} / {{missing}}",
            &[("name", "Lan"), ("token", "123456")],
        );
        assert_eq!(rendered, "Xin chào Lan, mã 123456 / {{missing}}");
    }

    fn queued_notification() -> Notification {
        Notification {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            organization_id: None,
            channel: "email".to_owned(),
            event_type: "email_verify".to_owned(),
            title: "Xác minh email của bạn".to_owned(),
            body: "Mã xác minh là 123456.".to_owned(),
            status: "queued".to_owned(),
            created_at: Utc::now(),
            sent_at: None,
            attempts: 0,
            next_attempt_at: None,
            last_error: None,
        }
    }

    #[test]
    fn build_message_sets_from_to_subject_body() {
        let notification = queued_notification();
        let message = build_email_message(
            &notification,
            "lan@example.vn",
            Some("Lan Nguyễn"),
            "no-reply@wedding.example.vn",
            Some("Wedding Hub"),
        )
        .expect("valid message");
        assert_eq!(message.from_email, "no-reply@wedding.example.vn");
        assert_eq!(message.from_name.as_deref(), Some("Wedding Hub"));
        assert_eq!(message.to_email, "lan@example.vn");
        assert_eq!(message.to_name.as_deref(), Some("Lan Nguyễn"));
        assert_eq!(message.subject, "Xác minh email của bạn");
        assert_eq!(message.body, "Mã xác minh là 123456.");
        assert_eq!(message.notification_id, notification.id);
    }

    #[test]
    fn build_message_sanitizes_header_injection() {
        let mut notification = queued_notification();
        notification.title = "Chào\r\nBcc: victim@example.vn".to_owned();
        let message = build_email_message(
            &notification,
            "lan@example.vn",
            Some("Lan\nBcc: victim@example.vn"),
            "no-reply@wedding.example.vn",
            Some("Wedding\r\nHub"),
        )
        .expect("sanitized message");
        for header in [
            &message.subject,
            message.to_name.as_deref().unwrap_or_default(),
            message.from_name.as_deref().unwrap_or_default(),
        ] {
            assert!(
                !header.contains('\r') && !header.contains('\n'),
                "{header:?}"
            );
        }
        assert_eq!(message.subject, "Chào Bcc: victim@example.vn");
        // A CRLF-bearing address is rejected outright, never sanitized in.
        assert!(build_email_message(
            &notification,
            "lan@example.vn\r\nBcc: victim@example.vn",
            None,
            "no-reply@wedding.example.vn",
            None,
        )
        .is_err());
        assert!(build_email_message(
            &notification,
            "not-an-email",
            None,
            "no-reply@wedding.example.vn",
            None,
        )
        .is_err());
    }

    struct FakeTransport {
        result: Result<(), String>,
        sent: std::sync::Mutex<Vec<EmailMessage>>,
    }

    #[async_trait]
    impl EmailTransport for FakeTransport {
        fn name(&self) -> &'static str {
            "fake"
        }

        async fn send(&self, message: &EmailMessage) -> Result<(), String> {
            self.sent.lock().expect("fake lock").push(message.clone());
            self.result.clone()
        }
    }

    #[tokio::test]
    async fn delivery_success_marks_sent_and_clears_retry_state() {
        let transport = FakeTransport {
            result: Ok(()),
            sent: std::sync::Mutex::new(Vec::new()),
        };
        let mut notification = queued_notification();
        notification.attempts = 2;
        notification.last_error = Some("previous failure".to_owned());
        let now = Utc::now();
        let updated = attempt_delivery(
            &transport,
            &notification,
            Some(("lan@example.vn", Some("Lan"))),
            "no-reply@wedding.example.vn",
            Some("Wedding Hub"),
            now,
        )
        .await;
        assert_eq!(updated.status, "sent");
        assert_eq!(updated.sent_at, Some(now));
        assert_eq!(updated.attempts, 3);
        assert_eq!(updated.next_attempt_at, None);
        assert_eq!(updated.last_error, None);
        assert_eq!(transport.sent.lock().expect("fake lock").len(), 1);
    }

    #[tokio::test]
    async fn delivery_failure_retries_with_backoff_then_fails() {
        let transport = FakeTransport {
            result: Err("smtp send: connection refused".to_owned()),
            sent: std::sync::Mutex::new(Vec::new()),
        };
        let now = Utc::now();
        let mut notification = queued_notification();
        // Attempts 1..4 stay queued with growing next_attempt_at.
        let mut previous_delay = chrono::Duration::zero();
        for attempt in 1..MAX_ATTEMPTS {
            notification = attempt_delivery(
                &transport,
                &notification,
                Some(("lan@example.vn", None)),
                "no-reply@wedding.example.vn",
                None,
                now,
            )
            .await;
            assert_eq!(notification.status, "queued", "attempt {attempt}");
            assert_eq!(notification.attempts, attempt);
            assert_eq!(
                notification.last_error.as_deref(),
                Some("smtp send: connection refused")
            );
            let delay = notification.next_attempt_at.expect("retry scheduled") - now;
            assert!(delay > previous_delay, "backoff grows: {delay}");
            previous_delay = delay;
        }
        // The 5th attempt exhausts retries.
        let updated = attempt_delivery(
            &transport,
            &notification,
            Some(("lan@example.vn", None)),
            "no-reply@wedding.example.vn",
            None,
            now,
        )
        .await;
        assert_eq!(updated.status, "failed");
        assert_eq!(updated.attempts, MAX_ATTEMPTS);
        assert_eq!(updated.next_attempt_at, None);
        assert!(updated.last_error.is_some());
    }

    #[tokio::test]
    async fn delivery_without_recipient_email_fails_permanently() {
        let transport = FakeTransport {
            result: Ok(()),
            sent: std::sync::Mutex::new(Vec::new()),
        };
        let updated = attempt_delivery(
            &transport,
            &queued_notification(),
            None,
            "no-reply@wedding.example.vn",
            None,
            Utc::now(),
        )
        .await;
        assert_eq!(updated.status, "failed");
        assert_eq!(
            updated.last_error.as_deref(),
            Some("recipient user has no email address")
        );
        assert!(
            transport.sent.lock().expect("fake lock").is_empty(),
            "nothing sent"
        );
    }

    #[tokio::test]
    async fn channel_placeholders_never_fake_a_send() {
        let notification = queued_notification();
        let adapters: [(&dyn ChannelAdapter, &str); 2] =
            [(&ZaloAdapter, "zalo"), (&SmsAdapter, "sms")];
        for (adapter, channel) in adapters {
            let err = adapter
                .send(&notification)
                .await
                .expect_err("placeholder must not send");
            assert!(
                err.contains(channel) && err.contains("not configured"),
                "{err}"
            );
        }
    }

    #[test]
    fn known_events_have_vietnamese_templates() {
        for event in [
            "email_verify",
            "phone_verify",
            "password_reset",
            "member_invited",
        ] {
            let (title, body) = render_event(event, &[("name", "Lan")]);
            assert!(!title.is_empty(), "{event} title");
            assert!(body.contains("Lan"), "{event} body renders name: {body}");
        }
    }
}
