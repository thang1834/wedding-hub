//! Media storage (feature #9): presigned upload/download with a local-disk
//! development mode and S3-compatible mode.
//!
//! Flow: `POST /media/presign-upload` validates type/size and creates a
//! `pending` asset, then the client uploads bytes directly (PUT to the
//! local endpoint, or PUT to a presigned S3 URL), then
//! `POST /media/{id}/confirm-upload` flips the asset to `ready`.
//!
//! S3 presigning is `SigV4` implemented by hand (HMAC-SHA256 built from the
//! `sha2` crate; no extra dependency). It is unit-tested for shape and
//! against the HMAC RFC 4231 vector, but UNVERIFIED against a real
//! S3/MinIO endpoint — confirm-upload in S3 mode does not HEAD the object.

use crate::audit;
use crate::auth::AuthUser;
use crate::config::StorageConfig;
use crate::error::{created, ok, ApiError, ApiResult};
use crate::models::MediaAsset;
use crate::rbac::{Principal, Scope};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Component, PathBuf};
use uuid::Uuid;

const ALLOWED_CONTENT_TYPES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
    "application/pdf",
    "video/mp4",
];

/// Pure validation for an upload declaration. Returns the specific error
/// codes from the API contract (422 `FILE_TYPE_NOT_ALLOWED` / `FILE_TOO_LARGE`).
pub fn validate_upload(
    content_type: &str,
    size_bytes: i64,
    max_upload_bytes: u64,
) -> ApiResult<()> {
    if !ALLOWED_CONTENT_TYPES.contains(&content_type) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "FILE_TYPE_NOT_ALLOWED",
            "Định dạng tệp chưa được hỗ trợ. Chỉ nhận ảnh (JPEG/PNG/WebP/GIF), PDF hoặc video MP4.",
        ));
    }
    if size_bytes <= 0 {
        return Err(ApiError::validation(
            "sizeBytes",
            "SIZE_INVALID",
            "Kích thước tệp phải lớn hơn 0.",
        ));
    }
    if u64::try_from(size_bytes).unwrap_or(u64::MAX) > max_upload_bytes {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "FILE_TOO_LARGE",
            "Tệp vượt quá dung lượng tối đa cho phép.",
        ));
    }
    Ok(())
}

/// Keep only safe filename characters; strip any directory components so a
/// crafted name cannot escape the storage prefix.
pub fn sanitize_filename(filename: &str) -> String {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or("file").trim();
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(['.', '-']).to_owned();
    if cleaned.is_empty() {
        "file".to_owned()
    } else {
        cleaned.chars().take(120).collect()
    }
}

fn planned_variants(content_type: &str) -> serde_json::Value {
    if content_type.starts_with("image/") {
        json!([
            { "kind": "thumbnail", "width": 320 },
            { "kind": "preview", "width": 1280 }
        ])
    } else {
        json!([])
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/media/presign-upload", post(presign_upload))
        .route("/api/v1/media/{id}/upload", put(upload_local))
        .route("/api/v1/media/{id}/confirm-upload", post(confirm_upload))
        .route("/api/v1/media/{id}/download-url", get(download_url))
        .route("/api/v1/media/{id}/download", get(download_local))
        .route("/api/v1/media/{id}", get(get_media))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PresignRequest {
    filename: String,
    content_type: String,
    size_bytes: i64,
    organization_id: Option<Uuid>,
    visibility: Option<String>,
}

async fn presign_upload(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    headers: HeaderMap,
    Json(body): Json<PresignRequest>,
) -> ApiResult<Response> {
    validate_upload(
        &body.content_type,
        body.size_bytes,
        state.config.storage.max_upload_bytes,
    )?;
    if let Some(organization_id) = body.organization_id {
        principal.require("media:upload", Scope::Organization(organization_id))?;
    }
    let visibility = match body.visibility.as_deref() {
        None | Some("private") => "private",
        Some("public") => "public",
        Some(_) => {
            return Err(ApiError::validation(
                "visibility",
                "VISIBILITY_INVALID",
                "Mức hiển thị chỉ nhận private hoặc public.",
            ))
        }
    };
    let asset_id = Uuid::new_v4();
    let prefix = body
        .organization_id
        .map_or_else(|| principal.user_id.to_string(), |org| org.to_string());
    let storage_key = format!("{prefix}/{asset_id}-{}", sanitize_filename(&body.filename));
    let asset = state
        .store
        .create_media(MediaAsset {
            id: asset_id,
            organization_id: body.organization_id,
            owner_user_id: principal.user_id,
            storage_key,
            original_filename: body.filename,
            content_type: body.content_type.clone(),
            size_bytes: body.size_bytes,
            status: "pending".to_owned(),
            visibility: visibility.to_owned(),
            variants: planned_variants(&body.content_type),
            created_at: Utc::now(),
        })
        .await?;
    let upload = if state.config.storage.s3_configured() {
        let url = presign_s3(&state.config.storage, "PUT", &asset.storage_key, Utc::now())?;
        json!({
            "method": "PUT",
            "url": url,
            "headers": { "Content-Type": asset.content_type },
            "expiresInSeconds": state.config.storage.presigned_ttl_seconds,
        })
    } else {
        json!({
            "method": "PUT",
            "url": format!("/api/v1/media/{}/upload", asset.id),
            "headers": { "Content-Type": asset.content_type },
            "expiresInSeconds": state.config.storage.presigned_ttl_seconds,
        })
    };
    Ok(created(
        &audit::request_id(&headers),
        json!({ "asset": asset, "upload": upload }),
    ))
}

/// Local-disk path for a storage key, rejecting traversal outside the
/// configured directory.
fn local_path(storage: &StorageConfig, storage_key: &str) -> ApiResult<PathBuf> {
    let mut path = PathBuf::from(&storage.local_dir);
    for component in std::path::Path::new(storage_key).components() {
        match component {
            Component::Normal(part) => path.push(part),
            _ => return Err(ApiError::not_found()),
        }
    }
    Ok(path)
}

async fn load_asset(state: &AppState, id: Uuid) -> ApiResult<MediaAsset> {
    state
        .store
        .media_by_id(id)
        .await?
        .ok_or_else(ApiError::not_found)
}

/// Read permission: owner, public asset, or org member with media:read.
/// Anything else is 404 so asset existence is not leaked cross-tenant.
fn can_read(principal: &Principal, asset: &MediaAsset) -> bool {
    asset.owner_user_id == principal.user_id
        || asset.visibility == "public"
        || asset.organization_id.is_some_and(|org| {
            principal
                .require("media:read", Scope::Organization(org))
                .is_ok()
        })
}

async fn upload_local(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<Response> {
    if state.config.storage.s3_configured() {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "DIRECT_UPLOAD_NOT_AVAILABLE",
            "Hệ thống đang dùng kho lưu trữ S3; vui lòng tải tệp qua đường dẫn đã ký.",
        ));
    }
    let mut asset = load_asset(&state, id).await?;
    if asset.owner_user_id != principal.user_id {
        return Err(ApiError::not_found());
    }
    if u64::try_from(body.len()).unwrap_or(u64::MAX) > state.config.storage.max_upload_bytes {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "FILE_TOO_LARGE",
            "Tệp vượt quá dung lượng tối đa cho phép.",
        ));
    }
    if i64::try_from(body.len()).unwrap_or(-1) != asset.size_bytes {
        return Err(ApiError::validation(
            "sizeBytes",
            "SIZE_MISMATCH",
            "Kích thước tệp tải lên không khớp với kích thước đã khai báo.",
        ));
    }
    let path = local_path(&state.config.storage, &asset.storage_key)?;
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| ApiError::internal("create media directory", &e))?;
    }
    tokio::fs::write(&path, &body)
        .await
        .map_err(|e| ApiError::internal("write media file", &e))?;
    "ready".clone_into(&mut asset.status);
    state.store.update_media(&asset).await?;
    audit::record(
        &state,
        asset.organization_id,
        Some(principal.user_id),
        "media.upload",
        "media_asset",
        Some(asset.id.to_string()),
        json!({ "storageKey": asset.storage_key, "sizeBytes": asset.size_bytes }),
    )
    .await;
    Ok(ok(&audit::request_id(&headers), asset))
}

async fn confirm_upload(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let mut asset = load_asset(&state, id).await?;
    if !can_read(&principal, &asset) {
        return Err(ApiError::not_found());
    }
    if state.config.storage.s3_configured() {
        // NOTE: no HEAD request against S3 yet (unverified path); the asset
        // is marked ready on the client's word. Add a signed HEAD check
        // before production use.
        tracing::warn!(asset_id = %asset.id, "confirm-upload in S3 mode without HEAD verification");
    } else {
        let path = local_path(&state.config.storage, &asset.storage_key)?;
        if !tokio::fs::try_exists(&path).await.unwrap_or(false) {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "UPLOAD_NOT_FOUND",
                "Chưa nhận được tệp tải lên; vui lòng tải tệp trước khi xác nhận.",
            ));
        }
    }
    "ready".clone_into(&mut asset.status);
    state.store.update_media(&asset).await?;
    audit::record(
        &state,
        asset.organization_id,
        Some(principal.user_id),
        "media.confirm_upload",
        "media_asset",
        Some(asset.id.to_string()),
        json!({ "storageKey": asset.storage_key }),
    )
    .await;
    Ok(ok(&audit::request_id(&headers), asset))
}

async fn download_url(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let asset = load_asset(&state, id).await?;
    if !can_read(&principal, &asset) {
        return Err(ApiError::not_found());
    }
    let url = if state.config.storage.s3_configured() {
        presign_s3(&state.config.storage, "GET", &asset.storage_key, Utc::now())?
    } else {
        format!("/api/v1/media/{}/download", asset.id)
    };
    Ok(ok(
        &audit::request_id(&headers),
        json!({
            "url": url,
            "expiresInSeconds": state.config.storage.presigned_ttl_seconds,
        }),
    ))
}

async fn download_local(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let asset = load_asset(&state, id).await?;
    if !can_read(&principal, &asset) {
        return Err(ApiError::not_found());
    }
    let path = local_path(&state.config.storage, &asset.storage_key)?;
    // Whole file in memory: fine for GĐ0 sizes (capped by
    // max_upload_bytes); switch to streaming before large videos.
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found())?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, asset.content_type)],
        bytes,
    )
        .into_response())
}

async fn get_media(
    State(state): State<AppState>,
    AuthUser(principal): AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let asset = load_asset(&state, id).await?;
    if !can_read(&principal, &asset) {
        return Err(ApiError::not_found());
    }
    Ok(ok(&audit::request_id(&headers), asset))
}

// ---------------------------------------------------------------------------
// SigV4 presigning (hand-rolled; unverified against real S3)
// ---------------------------------------------------------------------------

fn sha256_hex(data: &[u8]) -> String {
    hex_encode(&Sha256::digest(data))
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// HMAC-SHA256 per RFC 2104, built from the `sha2` crate.
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut key_block = [0_u8; BLOCK];
    if key.len() > BLOCK {
        key_block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(key_block.iter().map(|b| b ^ 0x36).collect::<Vec<_>>());
    inner.update(message);
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(key_block.iter().map(|b| b ^ 0x5c).collect::<Vec<_>>());
    outer.update(inner_hash);
    outer.finalize().into()
}

fn uri_encode(value: &str, encode_slash: bool) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            b'/' if !encode_slash => out.push('/'),
            _ => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

/// Build a presigned S3 URL (path-style when a custom endpoint is set,
/// virtual-hosted style otherwise). Signed headers: `host` only, payload
/// UNSIGNED-PAYLOAD — the standard presign shape.
pub fn presign_s3(
    storage: &StorageConfig,
    method: &str,
    storage_key: &str,
    now: DateTime<Utc>,
) -> ApiResult<String> {
    let (Some(bucket), Some(access_key), Some(secret)) = (
        storage.s3_bucket.as_deref(),
        storage.s3_access_key_id.as_deref(),
        storage.s3_secret_access_key.as_deref(),
    ) else {
        return Err(ApiError::internal(
            "presign_s3 called without S3 configuration",
            &"missing bucket/keys",
        ));
    };
    let (host, canonical_uri) = match storage.s3_endpoint.as_deref() {
        Some(endpoint) => {
            let trimmed = endpoint.trim_end_matches('/');
            let host = trimmed
                .split("://")
                .nth(1)
                .unwrap_or(trimmed)
                .split('/')
                .next()
                .unwrap_or(trimmed)
                .to_owned();
            (
                host,
                format!("/{bucket}/{}", uri_encode(storage_key, false)),
            )
        }
        None => (
            format!("{bucket}.s3.{}.amazonaws.com", storage.s3_region),
            format!("/{}", uri_encode(storage_key, false)),
        ),
    };
    let scheme = if storage
        .s3_endpoint
        .as_deref()
        .is_some_and(|e| e.starts_with("http://"))
    {
        "http"
    } else {
        "https"
    };
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.format("%Y%m%d").to_string();
    let scope = format!("{date_stamp}/{}/s3/aws4_request", storage.s3_region);
    let credential = format!("{access_key}/{scope}");
    let query_params: Vec<(&str, String)> = vec![
        ("X-Amz-Algorithm", "AWS4-HMAC-SHA256".to_owned()),
        ("X-Amz-Credential", credential),
        ("X-Amz-Date", amz_date.clone()),
        ("X-Amz-Expires", storage.presigned_ttl_seconds.to_string()),
        ("X-Amz-SignedHeaders", "host".to_owned()),
    ];
    let canonical_query = query_params
        .iter()
        .map(|(k, v)| format!("{}={}", uri_encode(k, true), uri_encode(v, true)))
        .collect::<Vec<_>>()
        .join("&");
    let canonical_request = format!(
        "{method}\n{canonical_uri}\n{canonical_query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD"
    );
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, storage.s3_region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex_encode(&hmac_sha256(&k_signing, string_to_sign.as_bytes()));
    Ok(format!(
        "{scheme}://{host}{canonical_uri}?{canonical_query}&X-Amz-Signature={signature}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_rejects_bad_type_and_oversize() {
        assert!(validate_upload("image/png", 1024, 1_000_000).is_ok());
        let err = validate_upload("application/x-msdownload", 1024, 1_000_000)
            .expect_err("exe must be rejected");
        assert_eq!(err.code, "FILE_TYPE_NOT_ALLOWED");
        let err = validate_upload("image/png", 2_000_000, 1_000_000)
            .expect_err("oversize must be rejected");
        assert_eq!(err.code, "FILE_TOO_LARGE");
    }

    #[test]
    fn filename_sanitization_strips_paths_and_unsafe_chars() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename("ảnh cưới (1).jpg"), "nh-c--i--1-.jpg");
        assert_eq!(sanitize_filename(""), "file");
        assert_eq!(sanitize_filename("normal-name_2.png"), "normal-name_2.png");
    }

    #[test]
    fn hmac_sha256_matches_rfc4231_vector() {
        // RFC 4231 test case 1: key = 0x0b * 20, data = "Hi There".
        let mac = hmac_sha256(&[0x0b_u8; 20], b"Hi There");
        let hex = hex_encode(&mac);
        assert_eq!(
            hex,
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn presigned_url_has_sigv4_shape() {
        let storage = StorageConfig {
            local_dir: "./data/media".to_owned(),
            s3_endpoint: None,
            s3_region: "ap-southeast-1".to_owned(),
            s3_bucket: Some("wedding-hub-test".to_owned()),
            s3_access_key_id: Some("AKIDEXAMPLE".to_owned()),
            s3_secret_access_key: Some("secret-example".to_owned()),
            s3_public_base_url: None,
            presigned_ttl_seconds: 900,
            max_upload_bytes: 1024,
        };
        let now = DateTime::from_timestamp(1_700_000_000, 0).expect("timestamp");
        let url = presign_s3(&storage, "PUT", "org/abc-photo.jpg", now).expect("presign");
        assert!(url.starts_with(
            "https://wedding-hub-test.s3.ap-southeast-1.amazonaws.com/org/abc-photo.jpg?"
        ));
        assert!(url.contains("X-Amz-Algorithm=AWS4-HMAC-SHA256"));
        assert!(url.contains("X-Amz-Expires=900"));
        assert!(url.contains("X-Amz-Signature="));
        // Deterministic for the same inputs.
        let again = presign_s3(&storage, "PUT", "org/abc-photo.jpg", now).expect("presign");
        assert_eq!(url, again);
    }
}
