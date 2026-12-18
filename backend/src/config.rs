//! Fail-fast environment configuration (feature #1).
//!
//! Required variables abort startup with a clear message naming the missing
//! variable. Optional integrations (PostgreSQL, Redis, S3, SMTP) degrade to
//! documented development fallbacks when unset, except in production where
//! `DATABASE_URL` and a strong `JWT_SECRET` are mandatory.

use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub host: String,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_access_ttl_seconds: i64,
    pub jwt_refresh_ttl_seconds: i64,
    /// `None` = in-memory development store (data lost on restart).
    pub database_url: Option<String>,
    pub database_max_connections: u32,
    /// `None` = in-memory cache / rate-limit / job queue fallback.
    pub redis_url: Option<String>,
    pub redis_key_prefix: String,
    pub storage: StorageConfig,
    pub smtp_from_email: String,
    pub seed_demo_data: bool,
    pub rate_limit_auth_per_minute: u32,
}

#[derive(Debug, Clone)]
pub struct StorageConfig {
    /// Local directory used when S3 is not configured (development only).
    pub local_dir: String,
    pub s3_endpoint: Option<String>,
    pub s3_region: String,
    pub s3_bucket: Option<String>,
    pub s3_access_key_id: Option<String>,
    pub s3_secret_access_key: Option<String>,
    pub s3_public_base_url: Option<String>,
    pub presigned_ttl_seconds: u64,
    pub max_upload_bytes: u64,
}

impl StorageConfig {
    pub fn s3_configured(&self) -> bool {
        self.s3_bucket.is_some()
            && self.s3_access_key_id.is_some()
            && self.s3_secret_access_key.is_some()
    }
}

fn required(name: &str) -> Result<String, String> {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(format!(
            "missing required environment variable {name}; see .env.example"
        )),
    }
}

fn optional(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn parse_or<T: std::str::FromStr>(name: &str, default: T) -> Result<T, String> {
    match optional(name) {
        Some(raw) => raw
            .parse::<T>()
            .map_err(|_| format!("environment variable {name} has an invalid value: {raw:?}")),
        None => Ok(default),
    }
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let app_env = optional("APP_ENV").unwrap_or_else(|| "development".to_owned());
        let is_production = app_env == "production";

        let jwt_secret = required("JWT_SECRET")?;
        if jwt_secret.len() < 32 {
            return Err(
                "JWT_SECRET must be at least 32 characters; generate a long random value"
                    .to_owned(),
            );
        }
        if is_production && jwt_secret.starts_with("change-me") {
            return Err("JWT_SECRET still contains the placeholder value".to_owned());
        }

        let database_url = optional("DATABASE_URL");
        if is_production && database_url.is_none() {
            return Err(
                "missing required environment variable DATABASE_URL in production".to_owned(),
            );
        }

        Ok(Self {
            app_env,
            host: optional("BACKEND_HOST").unwrap_or_else(|| "127.0.0.1".to_owned()),
            port: parse_or("BACKEND_PORT", 8080_u16)?,
            jwt_secret,
            jwt_access_ttl_seconds: parse_or("JWT_ACCESS_TTL_SECONDS", 900_i64)?,
            jwt_refresh_ttl_seconds: parse_or("JWT_REFRESH_TTL_SECONDS", 2_592_000_i64)?,
            database_url,
            database_max_connections: parse_or("DATABASE_MAX_CONNECTIONS", 20_u32)?,
            redis_url: optional("REDIS_URL"),
            redis_key_prefix: optional("REDIS_KEY_PREFIX")
                .unwrap_or_else(|| "wedding-hub:".to_owned()),
            storage: StorageConfig {
                local_dir: optional("MEDIA_LOCAL_DIR").unwrap_or_else(|| "./data/media".to_owned()),
                s3_endpoint: optional("S3_ENDPOINT"),
                s3_region: optional("S3_REGION").unwrap_or_else(|| "ap-southeast-1".to_owned()),
                s3_bucket: optional("S3_BUCKET"),
                s3_access_key_id: optional("S3_ACCESS_KEY_ID").filter(|v| v != "change-me"),
                s3_secret_access_key: optional("S3_SECRET_ACCESS_KEY").filter(|v| v != "change-me"),
                s3_public_base_url: optional("S3_PUBLIC_BASE_URL"),
                presigned_ttl_seconds: parse_or("S3_PRESIGNED_URL_TTL_SECONDS", 900_u64)?,
                max_upload_bytes: parse_or("MEDIA_MAX_UPLOAD_BYTES", 25 * 1024 * 1024_u64)?,
            },
            smtp_from_email: optional("SMTP_FROM_EMAIL")
                .unwrap_or_else(|| "no-reply@example.com".to_owned()),
            seed_demo_data: optional("SEED_DEMO_DATA").is_some_and(|v| v == "true"),
            rate_limit_auth_per_minute: parse_or("RATE_LIMIT_AUTH_PER_MINUTE", 30_u32)?,
        })
    }

    /// Test configuration: in-memory store, no external services.
    pub fn for_tests() -> Self {
        Self {
            app_env: "test".to_owned(),
            host: "127.0.0.1".to_owned(),
            port: 0,
            jwt_secret: "test-secret-that-is-at-least-32-chars-long".to_owned(),
            jwt_access_ttl_seconds: 900,
            jwt_refresh_ttl_seconds: 2_592_000,
            database_url: None,
            database_max_connections: 5,
            redis_url: None,
            redis_key_prefix: "wedding-hub-test:".to_owned(),
            storage: StorageConfig {
                local_dir: std::env::temp_dir()
                    .join("wedding-hub-test-media")
                    .to_string_lossy()
                    .into_owned(),
                s3_endpoint: None,
                s3_region: "ap-southeast-1".to_owned(),
                s3_bucket: None,
                s3_access_key_id: None,
                s3_secret_access_key: None,
                s3_public_base_url: None,
                presigned_ttl_seconds: 900,
                max_upload_bytes: 25 * 1024 * 1024,
            },
            smtp_from_email: "no-reply@example.com".to_owned(),
            seed_demo_data: false,
            rate_limit_auth_per_minute: 10_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_jwt_secret_fails_fast() {
        // SAFETY of test env mutation is not a concern here; the variable is
        // simply expected to be absent in the test environment.
        if env::var("JWT_SECRET").is_err() {
            let err = AppConfig::from_env().expect_err("must fail without JWT_SECRET");
            assert!(
                err.contains("JWT_SECRET"),
                "error names the variable: {err}"
            );
        }
    }
}
