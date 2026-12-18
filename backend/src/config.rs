//! Fail-fast environment configuration (feature #1).
//!
//! Required variables abort startup with a clear message naming the missing
//! variable. Optional integrations (PostgreSQL, Redis, S3, SMTP) degrade to
//! documented development fallbacks when unset, except in production where
//! `DATABASE_URL` and a strong `JWT_SECRET` are mandatory.

use std::collections::HashMap;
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
    /// Sender address kept for compatibility / the log transport. When
    /// `smtp` is configured this mirrors `smtp.from_email`.
    pub smtp_from_email: String,
    /// `None` = SMTP unconfigured; the email outbox uses the development
    /// log transport. Partial SMTP configuration is a startup error.
    pub smtp: Option<SmtpConfig>,
    pub seed_demo_data: bool,
    pub rate_limit_auth_per_minute: u32,
    /// `None` = Web Push sending unconfigured (#101); subscriptions can
    /// still register, delivery attempts report not-configured. Partial
    /// VAPID configuration is a startup error.
    pub vapid: Option<VapidConfig>,
    /// Platform-level Zalo OA access token fallback (#103). Per-org
    /// integration connections may carry their own token, which wins.
    /// `None` = Zalo sends report not-configured (never faked).
    pub zalo_oa_access_token: Option<String>,
    /// CNAME target shown in custom-domain DNS instructions (#108),
    /// e.g. `domains.weddinghub.example.vn`. `None` = instructions omit
    /// the CNAME row (TXT verification still works).
    pub custom_domain_cname_target: Option<String>,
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

/// How the SMTP connection is encrypted (`SMTP_TLS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmtpTls {
    /// Plain connection upgraded with STARTTLS (default, usually port 587).
    StartTls,
    /// TLS from the first byte (usually port 465).
    Implicit,
    /// No encryption. Only sensible for a trusted local relay; credentials
    /// and message bodies travel in clear text.
    None,
}

impl SmtpTls {
    fn default_port(self) -> u16 {
        match self {
            Self::StartTls => 587,
            Self::Implicit => 465,
            Self::None => 25,
        }
    }
}

/// Fully validated SMTP settings (feature #10). Built only when every
/// required `SMTP_*` variable is present; see [`parse_smtp_config`].
#[derive(Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from_email: String,
    pub from_name: Option<String>,
    pub tls: SmtpTls,
}

// Manual Debug so the password never lands in logs via `{:?}` on AppConfig.
impl std::fmt::Debug for SmtpConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SmtpConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &"[redacted]")
            .field("from_email", &self.from_email)
            .field("from_name", &self.from_name)
            .field("tls", &self.tls)
            .finish()
    }
}

/// Fully validated Web Push VAPID settings (feature #101, RFC 8292).
/// Keys are base64url (no padding): the public key is the 65-byte
/// uncompressed P-256 point, the private key the 32-byte scalar.
/// Generate a pair with `POST /api/v1/admin/push/vapid-keypair`
/// (admin-only, returns the pair once; nothing is stored server-side).
#[derive(Clone)]
pub struct VapidConfig {
    pub public_key: String,
    pub private_key: String,
    /// `mailto:` or `https:` contact URI sent as the JWT `sub` claim.
    pub subject: String,
}

// Manual Debug so the private key never lands in logs via `{:?}`.
impl std::fmt::Debug for VapidConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VapidConfig")
            .field("public_key", &self.public_key)
            .field("private_key", &"[redacted]")
            .field("subject", &self.subject)
            .finish()
    }
}

const VAPID_VARS: [&str; 3] = ["VAPID_PUBLIC_KEY", "VAPID_PRIVATE_KEY", "VAPID_SUBJECT"];

/// Decode a base64url value, tolerating padding and the standard
/// alphabet so keys pasted from common generators still parse.
pub fn decode_base64url(value: &str) -> Result<Vec<u8>, String> {
    use base64::Engine as _;
    let normalized: String = value
        .trim()
        .trim_end_matches('=')
        .chars()
        .map(|c| match c {
            '+' => '-',
            '/' => '_',
            other => other,
        })
        .collect();
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(normalized)
        .map_err(|error| format!("invalid base64url: {error}"))
}

/// Encode bytes as base64url without padding (JWK / VAPID wire form).
pub fn encode_base64url(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Parse and validate VAPID settings from raw environment values.
/// `Ok(None)` = unconfigured, `Err` names every missing/invalid
/// variable for a partial or malformed configuration. The key pair is
/// checked cryptographically: both halves must be valid P-256 material
/// and the private scalar must derive the configured public point.
pub fn parse_vapid_config<S: std::hash::BuildHasher>(
    vars: &HashMap<&str, String, S>,
) -> Result<Option<VapidConfig>, String> {
    let value = |name: &str| {
        vars.get(name)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty() && *v != "change-me")
    };
    if !VAPID_VARS.iter().any(|name| value(name).is_some()) {
        return Ok(None);
    }
    let missing: Vec<&str> = VAPID_VARS
        .iter()
        .copied()
        .filter(|name| value(name).is_none())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "partial VAPID configuration: missing {}; set all of VAPID_PUBLIC_KEY, \
             VAPID_PRIVATE_KEY and VAPID_SUBJECT, or unset every VAPID_* variable \
             to disable Web Push sending; see .env.example",
            missing.join(", ")
        ));
    }
    let (Some(public_key), Some(private_key), Some(subject)) = (
        value("VAPID_PUBLIC_KEY"),
        value("VAPID_PRIVATE_KEY"),
        value("VAPID_SUBJECT"),
    ) else {
        return Err("partial VAPID configuration".to_owned());
    };

    if !(subject.starts_with("mailto:") || subject.starts_with("https://"))
        || subject.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(format!(
            "environment variable VAPID_SUBJECT has an invalid value: {subject:?}; \
             expected a mailto: or https: URI (RFC 8292 sub claim)"
        ));
    }
    let public_bytes = decode_base64url(public_key).map_err(|error| {
        format!("environment variable VAPID_PUBLIC_KEY is not valid base64url: {error}")
    })?;
    if public_bytes.len() != 65 || public_bytes.first() != Some(&0x04) {
        return Err(
            "environment variable VAPID_PUBLIC_KEY must decode to a 65-byte \
             uncompressed P-256 point (0x04 || X || Y)"
                .to_owned(),
        );
    }
    p256::PublicKey::from_sec1_bytes(&public_bytes).map_err(|_| {
        "environment variable VAPID_PUBLIC_KEY is not a valid P-256 point".to_owned()
    })?;
    let private_bytes = decode_base64url(private_key).map_err(|error| {
        format!("environment variable VAPID_PRIVATE_KEY is not valid base64url: {error}")
    })?;
    if private_bytes.len() != 32 {
        return Err(
            "environment variable VAPID_PRIVATE_KEY must decode to the 32-byte \
             P-256 private scalar"
                .to_owned(),
        );
    }
    let secret = p256::SecretKey::from_slice(&private_bytes).map_err(|_| {
        "environment variable VAPID_PRIVATE_KEY is not a valid P-256 scalar".to_owned()
    })?;
    if secret.public_key().to_sec1_bytes().as_ref() != public_bytes.as_slice() {
        return Err(
            "VAPID_PRIVATE_KEY does not derive VAPID_PUBLIC_KEY; generate a \
             matching pair (POST /api/v1/admin/push/vapid-keypair)"
                .to_owned(),
        );
    }
    Ok(Some(VapidConfig {
        public_key: encode_base64url(&public_bytes),
        private_key: encode_base64url(&private_bytes),
        subject: subject.to_owned(),
    }))
}

/// Variables that switch SMTP on. `SMTP_FROM_EMAIL` / `SMTP_FROM_NAME`
/// alone only set the sender identity (the historical behaviour) and keep
/// the development log transport; setting any of these requires the full
/// required set, otherwise startup fails naming what is missing.
const SMTP_TRIGGER_VARS: [&str; 6] = [
    "SMTP_HOST",
    "SMTP_PORT",
    "SMTP_USERNAME",
    "SMTP_USER",
    "SMTP_PASSWORD",
    "SMTP_TLS",
];

fn smtp_value<'a, S: std::hash::BuildHasher>(
    vars: &'a HashMap<&str, String, S>,
    name: &str,
) -> Option<&'a str> {
    vars.get(name)
        .map(|v| v.trim())
        .filter(|v| !v.is_empty() && *v != "change-me")
}

fn looks_like_email(value: &str) -> bool {
    let mut parts = value.split('@');
    matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(local), Some(domain), None)
            if !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
    ) && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Parse and validate SMTP settings from raw environment values.
///
/// Returns `Ok(None)` when SMTP is unconfigured (development log
/// transport), `Ok(Some(_))` for a complete configuration, and `Err`
/// naming every missing/invalid variable for a partial one.
pub fn parse_smtp_config<S: std::hash::BuildHasher>(
    vars: &HashMap<&str, String, S>,
) -> Result<Option<SmtpConfig>, String> {
    if !SMTP_TRIGGER_VARS
        .iter()
        .any(|name| smtp_value(vars, name).is_some())
    {
        return Ok(None);
    }

    let host = smtp_value(vars, "SMTP_HOST");
    // SMTP_USERNAME is canonical; SMTP_USER is accepted as an alias.
    let username = smtp_value(vars, "SMTP_USERNAME").or_else(|| smtp_value(vars, "SMTP_USER"));
    let password = smtp_value(vars, "SMTP_PASSWORD");
    let from_email = smtp_value(vars, "SMTP_FROM_EMAIL");

    let mut missing: Vec<&str> = Vec::new();
    if host.is_none() {
        missing.push("SMTP_HOST");
    }
    if username.is_none() {
        missing.push("SMTP_USERNAME (or SMTP_USER)");
    }
    if password.is_none() {
        missing.push("SMTP_PASSWORD");
    }
    if from_email.is_none() {
        missing.push("SMTP_FROM_EMAIL");
    }
    if !missing.is_empty() {
        return Err(format!(
            "partial SMTP configuration: missing {}; set all of SMTP_HOST, \
             SMTP_USERNAME, SMTP_PASSWORD and SMTP_FROM_EMAIL, or unset every \
             SMTP_* variable to use the development log transport; see .env.example",
            missing.join(", ")
        ));
    }
    // All four are present after the check above.
    let (Some(host), Some(username), Some(password), Some(from_email)) =
        (host, username, password, from_email)
    else {
        return Err("partial SMTP configuration".to_owned());
    };

    if host.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!(
            "environment variable SMTP_HOST has an invalid value: {host:?}"
        ));
    }
    if !looks_like_email(from_email) {
        return Err(format!(
            "environment variable SMTP_FROM_EMAIL has an invalid value: {from_email:?}"
        ));
    }

    let tls = match smtp_value(vars, "SMTP_TLS") {
        None => SmtpTls::StartTls,
        Some(raw) => match raw.to_ascii_lowercase().as_str() {
            "starttls" => SmtpTls::StartTls,
            "implicit" => SmtpTls::Implicit,
            "none" => SmtpTls::None,
            _ => {
                return Err(format!(
                    "environment variable SMTP_TLS has an invalid value: {raw:?}; \
                     expected starttls, implicit or none"
                ))
            }
        },
    };

    let port = match smtp_value(vars, "SMTP_PORT") {
        None => tls.default_port(),
        Some(raw) => match raw.parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                return Err(format!(
                    "environment variable SMTP_PORT has an invalid value: {raw:?}"
                ))
            }
        },
    };

    Ok(Some(SmtpConfig {
        host: host.to_owned(),
        port,
        username: username.to_owned(),
        // Passwords may legitimately contain spaces; keep the raw value.
        password: vars
            .get("SMTP_PASSWORD")
            .cloned()
            .unwrap_or_else(|| password.to_owned()),
        from_email: from_email.to_owned(),
        from_name: smtp_value(vars, "SMTP_FROM_NAME").map(str::to_owned),
        tls,
    }))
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

        let smtp_vars: HashMap<&str, String> = [
            "SMTP_HOST",
            "SMTP_PORT",
            "SMTP_USERNAME",
            "SMTP_USER",
            "SMTP_PASSWORD",
            "SMTP_FROM_EMAIL",
            "SMTP_FROM_NAME",
            "SMTP_TLS",
        ]
        .into_iter()
        .filter_map(|name| optional(name).map(|value| (name, value)))
        .collect();
        let smtp = parse_smtp_config(&smtp_vars)?;
        let vapid_vars: HashMap<&str, String> = VAPID_VARS
            .into_iter()
            .filter_map(|name| optional(name).map(|value| (name, value)))
            .collect();
        let vapid = parse_vapid_config(&vapid_vars)?;
        let smtp_from_email = smtp
            .as_ref()
            .map(|smtp| smtp.from_email.clone())
            .or_else(|| optional("SMTP_FROM_EMAIL"))
            .unwrap_or_else(|| "no-reply@example.com".to_owned());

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
            smtp_from_email,
            smtp,
            seed_demo_data: optional("SEED_DEMO_DATA").is_some_and(|v| v == "true"),
            rate_limit_auth_per_minute: parse_or("RATE_LIMIT_AUTH_PER_MINUTE", 30_u32)?,
            vapid,
            zalo_oa_access_token: optional("ZALO_OA_ACCESS_TOKEN").filter(|v| v != "change-me"),
            custom_domain_cname_target: optional("CUSTOM_DOMAIN_CNAME_TARGET")
                .map(|v| v.trim().trim_end_matches('.').to_lowercase()),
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
            smtp: None,
            seed_demo_data: false,
            rate_limit_auth_per_minute: 10_000,
            vapid: None,
            zalo_oa_access_token: None,
            custom_domain_cname_target: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn smtp_vars(pairs: &[(&'static str, &str)]) -> HashMap<&'static str, String> {
        pairs
            .iter()
            .map(|(name, value)| (*name, (*value).to_owned()))
            .collect()
    }

    #[test]
    fn smtp_unconfigured_uses_log_transport() {
        assert!(parse_smtp_config(&HashMap::new())
            .expect("empty is valid")
            .is_none());
        // Sender identity alone (historical config) stays unconfigured.
        let vars = smtp_vars(&[("SMTP_FROM_EMAIL", "no-reply@wedding.example.vn")]);
        assert!(parse_smtp_config(&vars).expect("from only").is_none());
        // Placeholder credentials from .env.example count as unset.
        let vars = smtp_vars(&[
            ("SMTP_USERNAME", "change-me"),
            ("SMTP_PASSWORD", "change-me"),
        ]);
        assert!(parse_smtp_config(&vars).expect("placeholders").is_none());
    }

    #[test]
    fn smtp_partial_config_names_missing_vars() {
        let vars = smtp_vars(&[("SMTP_HOST", "smtp.example.vn")]);
        let err = parse_smtp_config(&vars).expect_err("partial must fail");
        assert!(err.contains("SMTP_USERNAME"), "{err}");
        assert!(err.contains("SMTP_PASSWORD"), "{err}");
        assert!(err.contains("SMTP_FROM_EMAIL"), "{err}");
        assert!(!err.contains("missing SMTP_HOST"), "{err}");
    }

    #[test]
    fn smtp_full_config_defaults_starttls_587() {
        let vars = smtp_vars(&[
            ("SMTP_HOST", "smtp.example.vn"),
            ("SMTP_USER", "mailer"), // alias accepted
            ("SMTP_PASSWORD", "secret"),
            ("SMTP_FROM_EMAIL", "no-reply@wedding.example.vn"),
            ("SMTP_FROM_NAME", "Wedding Hub"),
        ]);
        let smtp = parse_smtp_config(&vars)
            .expect("valid")
            .expect("configured");
        assert_eq!(smtp.host, "smtp.example.vn");
        assert_eq!(smtp.port, 587);
        assert_eq!(smtp.username, "mailer");
        assert_eq!(smtp.tls, SmtpTls::StartTls);
        assert_eq!(smtp.from_name.as_deref(), Some("Wedding Hub"));
        assert!(
            !format!("{smtp:?}").contains("secret"),
            "debug redacts password"
        );
    }

    #[test]
    fn smtp_tls_modes_and_default_ports() {
        for (raw, tls, port) in [
            ("implicit", SmtpTls::Implicit, 465),
            ("NONE", SmtpTls::None, 25),
            ("starttls", SmtpTls::StartTls, 587),
        ] {
            let vars = smtp_vars(&[
                ("SMTP_HOST", "smtp.example.vn"),
                ("SMTP_USERNAME", "mailer"),
                ("SMTP_PASSWORD", "secret"),
                ("SMTP_FROM_EMAIL", "no-reply@wedding.example.vn"),
                ("SMTP_TLS", raw),
            ]);
            let smtp = parse_smtp_config(&vars).expect("valid").expect("set");
            assert_eq!(smtp.tls, tls, "{raw}");
            assert_eq!(smtp.port, port, "{raw}");
        }
    }

    #[test]
    fn smtp_invalid_values_are_rejected() {
        let base = [
            ("SMTP_HOST", "smtp.example.vn"),
            ("SMTP_USERNAME", "mailer"),
            ("SMTP_PASSWORD", "secret"),
            ("SMTP_FROM_EMAIL", "no-reply@wedding.example.vn"),
        ];
        for (name, value) in [
            ("SMTP_TLS", "ssl"),
            ("SMTP_PORT", "0"),
            ("SMTP_PORT", "not-a-port"),
            ("SMTP_FROM_EMAIL", "not-an-email"),
            ("SMTP_HOST", "bad host"),
        ] {
            let mut vars = smtp_vars(&base);
            vars.insert(name, value.to_owned());
            let err = parse_smtp_config(&vars).expect_err("invalid must fail");
            assert!(err.contains(name), "{name}={value}: {err}");
        }
    }

    fn vapid_test_pair() -> (String, String) {
        // Deterministic throwaway scalar (test fixture only, never a real key).
        let scalar: Vec<u8> = (1_u8..=32).collect();
        let secret = p256::SecretKey::from_slice(&scalar).expect("scalar");
        (
            encode_base64url(secret.public_key().to_sec1_bytes().as_ref()),
            encode_base64url(&scalar),
        )
    }

    #[test]
    fn vapid_unconfigured_and_partial() {
        assert!(parse_vapid_config(&HashMap::new())
            .expect("empty is valid")
            .is_none());
        let vars = smtp_vars(&[("VAPID_PUBLIC_KEY", "abc")]);
        let err = parse_vapid_config(&vars).expect_err("partial must fail");
        assert!(err.contains("VAPID_PRIVATE_KEY"), "{err}");
        assert!(err.contains("VAPID_SUBJECT"), "{err}");
    }

    #[test]
    fn vapid_valid_pair_and_mismatch_rejected() {
        let (public_key, private_key) = vapid_test_pair();
        let vars = smtp_vars(&[
            ("VAPID_PUBLIC_KEY", &public_key),
            ("VAPID_PRIVATE_KEY", &private_key),
            ("VAPID_SUBJECT", "mailto:ops@example.vn"),
        ]);
        let vapid = parse_vapid_config(&vars)
            .expect("valid")
            .expect("configured");
        assert_eq!(vapid.public_key, public_key);
        assert!(
            !format!("{vapid:?}").contains(&private_key),
            "debug redacts private key"
        );
        // A different (valid) public point must not pair with this scalar.
        let other_scalar: Vec<u8> = (33_u8..=64).collect();
        let other_public = encode_base64url(
            p256::SecretKey::from_slice(&other_scalar)
                .expect("scalar")
                .public_key()
                .to_sec1_bytes()
                .as_ref(),
        );
        let vars = smtp_vars(&[
            ("VAPID_PUBLIC_KEY", &other_public),
            ("VAPID_PRIVATE_KEY", &private_key),
            ("VAPID_SUBJECT", "mailto:ops@example.vn"),
        ]);
        let err = parse_vapid_config(&vars).expect_err("mismatch must fail");
        assert!(err.contains("does not derive"), "{err}");
        // Bad subject / bad key material are named.
        for (name, value) in [
            ("VAPID_SUBJECT", "ops@example.vn"),
            ("VAPID_PUBLIC_KEY", "not-base64!!"),
            ("VAPID_PRIVATE_KEY", "AAAA"),
        ] {
            let mut vars = smtp_vars(&[
                ("VAPID_PUBLIC_KEY", &public_key),
                ("VAPID_PRIVATE_KEY", &private_key),
                ("VAPID_SUBJECT", "https://example.vn/contact"),
            ]);
            vars.insert(name, value.to_owned());
            let err = parse_vapid_config(&vars).expect_err("invalid must fail");
            assert!(err.contains(name), "{name}={value}: {err}");
        }
    }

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
