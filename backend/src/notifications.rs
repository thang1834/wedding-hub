//! Notifications (feature #10): in-app + email outbox.
//!
//! Templates live in code (mirrored into `notification_templates` by
//! migration 0002) with `{{var}}` substitution. `notify` writes an in-app
//! notification (immediately `sent`) and queues an email row. A background
//! worker drains the email outbox every 5 seconds.
//!
//! SMTP transport is NOT wired yet: the worker uses a development log
//! transport that logs only the notification id / event / user id (never
//! the body, which may contain a verification token) and marks the row
//! sent. Wiring a real SMTP/provider transport is a follow-up; the outbox
//! contract (queued → sent + `sent_at`) stays the same.

use crate::audit;
use crate::auth::AuthUser;
use crate::error::{ok, ApiError, ApiResult};
use crate::models::Notification;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;
use uuid::Uuid;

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

/// Create in-app (sent) + email (queued) notifications for one event.
pub async fn notify(
    state: &AppState,
    user_id: Uuid,
    organization_id: Option<Uuid>,
    event_type: &str,
    vars: &[(&str, &str)],
) -> ApiResult<()> {
    let (title, body) = render_event(event_type, vars);
    let now = Utc::now();
    for (channel, status, sent_at) in [("in_app", "sent", Some(now)), ("email", "queued", None)] {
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
            })
            .await?;
    }
    Ok(())
}

/// Drain the email outbox forever. Development log transport only — see the
/// module docs. Never logs the notification body (may contain tokens).
pub fn spawn_worker(state: AppState) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(5));
        loop {
            ticker.tick().await;
            match state.store.queued_email_notifications(20).await {
                Ok(queued) => {
                    for mut notification in queued {
                        tracing::info!(
                            notification_id = %notification.id,
                            user_id = %notification.user_id,
                            event_type = %notification.event_type,
                            "email outbox (log transport): would send email"
                        );
                        "sent".clone_into(&mut notification.status);
                        notification.sent_at = Some(Utc::now());
                        if let Err(error) = state.store.update_notification(&notification).await {
                            tracing::warn!(
                                %error,
                                notification_id = %notification.id,
                                "failed to mark email notification sent"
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreferencesRequest {
    email_enabled: Option<bool>,
    in_app_enabled: Option<bool>,
}

/// Preferences are stored in the cache (`pref:{user_id}`) as a simple GĐ0
/// implementation. Limitation: with the in-memory cache they are lost on
/// restart and not shared between instances; a preferences table is the
/// follow-up when notification settings become a product surface.
async fn update_preferences(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    headers: HeaderMap,
    Json(body): Json<PreferencesRequest>,
) -> ApiResult<Response> {
    let key = format!("pref:{}", principal.user_id);
    let current = state.cache.get(&key).await?;
    let mut preferences: serde_json::Value = current
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_else(|| json!({ "emailEnabled": true, "inAppEnabled": true }));
    if let Some(email_enabled) = body.email_enabled {
        preferences["emailEnabled"] = json!(email_enabled);
    }
    if let Some(in_app_enabled) = body.in_app_enabled {
        preferences["inAppEnabled"] = json!(in_app_enabled);
    }
    state
        .cache
        .set(&key, &preferences.to_string(), 365 * 24 * 3600)
        .await?;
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
