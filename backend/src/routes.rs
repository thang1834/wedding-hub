//! Router assembly, request-id middleware and health endpoints (feature #1).

use crate::error::{ok, ApiError, ApiResult};
use crate::state::AppState;
use crate::{
    auth, booking, growth, marketplace, media, notifications, orgs, planning, platform_ext,
    vendor_ops,
};
use axum::extract::{Request, State};
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::get;
use axum::{Extension, Router};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};
use uuid::Uuid;

/// Process-wide request counter exposed at `/metrics` (feature #13).
static REQUEST_COUNT: AtomicU64 = AtomicU64::new(0);

/// Per-request correlation id, inserted by [`request_id_middleware`] and
/// echoed in the `x-request-id` response header and envelope `meta`.
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

async fn request_id_middleware(mut request: Request, next: Next) -> Response {
    REQUEST_COUNT.fetch_add(1, Ordering::Relaxed);
    let request_id = request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 128)
        .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned);
    // Make the id visible to handlers that read the header directly as well
    // as through the extension.
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        request
            .headers_mut()
            .insert(HeaderName::from_static("x-request-id"), value);
    }
    request
        .extensions_mut()
        .insert(RequestId(request_id.clone()));
    let mut response = next.run(request).await;
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("x-request-id"), value);
    }
    response
}

async fn health(Extension(request_id): Extension<RequestId>) -> ApiResult<Response> {
    Ok(ok(&request_id.0, json!({ "status": "ok" })))
}

async fn ready(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Response> {
    Ok(ok(
        &request_id.0,
        json!({
            "status": "ok",
            "store": state.store.kind(),
            "cache": state.cache.kind(),
        }),
    ))
}

async fn metrics() -> Response {
    use axum::response::IntoResponse;
    let body = format!(
        "# TYPE wedding_hub_http_requests_total counter\nwedding_hub_http_requests_total {}\n",
        REQUEST_COUNT.load(Ordering::Relaxed)
    );
    ([("content-type", "text/plain; version=0.0.4")], body).into_response()
}

async fn not_found() -> ApiError {
    ApiError::not_found()
}

/// Build the full HTTP application. The audit-log router is merged by
/// `notifications::router` (see that module), so it is reachable here too.
pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/api/v1/health", get(ready))
        .route("/metrics", get(metrics))
        .merge(auth::router())
        .merge(orgs::router())
        .merge(media::router())
        .merge(notifications::router())
        .merge(planning::router())
        .merge(marketplace::router())
        .merge(booking::router())
        .merge(vendor_ops::router())
        .merge(growth::router())
        .merge(platform_ext::router())
        .fallback(not_found)
        // #108: annotate requests arriving on a vendor custom domain
        // with x-wedding-hub-org-id / domain status (no-op otherwise).
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            platform_ext::host_routing_middleware,
        ))
        // Media uploads are validated against MEDIA_MAX_UPLOAD_BYTES (25 MiB
        // default) in the handler; lift axum's 2 MiB default body limit.
        .layer(axum::extract::DefaultBodyLimit::max(32 * 1024 * 1024))
        .layer(axum::middleware::from_fn(request_id_middleware))
        .with_state(state)
}
