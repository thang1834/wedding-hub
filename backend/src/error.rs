//! Unified API error envelope (docs/03-backend-data/api-error-codes.md).
//!
//! Every response is `{ data, meta: { requestId, ... }, error }`. Error codes
//! are stable `SCREAMING_SNAKE_CASE` contract values; messages are Vietnamese
//! and safe to display.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub details: Option<Value>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            details: None,
        }
    }

    #[must_use]
    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn validation(field: &str, code: &'static str, message: &str) -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "VALIDATION_FAILED",
            "Dữ liệu chưa hợp lệ.",
        )
        .with_details(json!([{ "field": field, "code": code, "message": message }]))
    }

    pub fn unauthenticated() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "UNAUTHENTICATED",
            "Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại.",
        )
    }

    pub fn invalid_credentials() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_CREDENTIALS",
            "Email/số điện thoại hoặc mật khẩu không đúng.",
        )
    }

    pub fn forbidden() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Bạn không có quyền thực hiện thao tác này.",
        )
    }

    pub fn not_a_member() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "NOT_A_MEMBER",
            "Bạn không thuộc tổ chức này.",
        )
    }

    pub fn not_found() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Không tìm thấy dữ liệu yêu cầu.",
        )
    }

    pub fn conflict(code: &'static str, message: &str) -> Self {
        Self::new(StatusCode::CONFLICT, code, message)
    }

    pub fn rate_limited() -> Self {
        Self::new(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Bạn thao tác quá nhanh, vui lòng chờ một lát rồi thử lại.",
        )
    }

    pub fn internal(context: &str, source: &dyn std::fmt::Display) -> Self {
        tracing::error!(context, error = %source, "internal error");
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            "Hệ thống gặp sự cố, vui lòng thử lại sau.",
        )
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope<T: Serialize> {
    pub data: Option<T>,
    pub meta: Value,
    pub error: Option<ErrorBody>,
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

/// Success response carrying the request id in `meta`.
pub fn ok<T: Serialize>(request_id: &str, data: T) -> Response {
    (
        StatusCode::OK,
        Json(Envelope {
            data: Some(data),
            meta: json!({ "requestId": request_id }),
            error: None,
        }),
    )
        .into_response()
}

pub fn created<T: Serialize>(request_id: &str, data: T) -> Response {
    (
        StatusCode::CREATED,
        Json(Envelope {
            data: Some(data),
            meta: json!({ "requestId": request_id }),
            error: None,
        }),
    )
        .into_response()
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Envelope::<Value> {
            data: None,
            meta: json!({}),
            error: Some(ErrorBody {
                code: self.code,
                message: self.message,
                details: self.details,
            }),
        };
        (self.status, Json(body)).into_response()
    }
}
