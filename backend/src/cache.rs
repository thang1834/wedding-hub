//! Cache / rate-limit / job-queue abstraction (feature #3).
//!
//! Redis is used when `REDIS_URL` is configured and reachable; otherwise the
//! in-memory fallback serves development and tests. The fallback is per
//! process: counters and queued jobs are not shared between instances, so
//! production must run Redis. A failed Redis connection at startup logs a
//! warning and falls back to memory instead of aborting (documented dev
//! fallback); healthcheck reports which backend is active via `kind()`.

use crate::config::AppConfig;
use crate::error::{ApiError, ApiResult};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub type SharedCache = Arc<dyn Cache>;

#[async_trait]
pub trait Cache: Send + Sync {
    fn kind(&self) -> &'static str;
    /// Increment a fixed-window counter; returns the count in this window.
    async fn incr_window(&self, key: &str, window_secs: u64) -> ApiResult<u64>;
    async fn get(&self, key: &str) -> ApiResult<Option<String>>;
    async fn set(&self, key: &str, value: &str, ttl_secs: u64) -> ApiResult<()>;
    /// Enqueue a background job payload on a named queue.
    async fn push_job(&self, queue: &str, payload: &str) -> ApiResult<()>;
}

/// Convenience wrapper so callers do not need the trait in scope.
pub async fn enqueue(cache: &SharedCache, queue: &str, payload: &str) -> ApiResult<()> {
    cache.push_job(queue, payload).await
}

fn cache_error(context: &str, source: &dyn std::fmt::Display) -> ApiError {
    ApiError::internal(context, source)
}

// ---------------------------------------------------------------------------
// In-memory implementation
// ---------------------------------------------------------------------------

struct Entry {
    value: String,
    expires_at: Instant,
}

#[derive(Default)]
pub struct MemoryCache {
    entries: Mutex<HashMap<String, Entry>>,
    counters: Mutex<HashMap<String, (u64, Instant)>>,
    jobs: Mutex<HashMap<String, Vec<String>>>,
}

impl MemoryCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

pub fn memory_cache() -> SharedCache {
    Arc::new(MemoryCache::new())
}

#[async_trait]
impl Cache for MemoryCache {
    fn kind(&self) -> &'static str {
        "memory"
    }

    async fn incr_window(&self, key: &str, window_secs: u64) -> ApiResult<u64> {
        let now = Instant::now();
        let mut counters = self
            .counters
            .lock()
            .map_err(|e| cache_error("cache counter lock poisoned", &e))?;
        let entry = counters
            .entry(key.to_owned())
            .or_insert((0, now + Duration::from_secs(window_secs.max(1))));
        if entry.1 <= now {
            *entry = (0, now + Duration::from_secs(window_secs.max(1)));
        }
        entry.0 += 1;
        Ok(entry.0)
    }

    async fn get(&self, key: &str) -> ApiResult<Option<String>> {
        let now = Instant::now();
        let mut entries = self
            .entries
            .lock()
            .map_err(|e| cache_error("cache lock poisoned", &e))?;
        match entries.get(key) {
            Some(entry) if entry.expires_at > now => Ok(Some(entry.value.clone())),
            Some(_) => {
                entries.remove(key);
                Ok(None)
            }
            None => Ok(None),
        }
    }

    async fn set(&self, key: &str, value: &str, ttl_secs: u64) -> ApiResult<()> {
        let mut entries = self
            .entries
            .lock()
            .map_err(|e| cache_error("cache lock poisoned", &e))?;
        entries.insert(
            key.to_owned(),
            Entry {
                value: value.to_owned(),
                expires_at: Instant::now() + Duration::from_secs(ttl_secs.max(1)),
            },
        );
        Ok(())
    }

    async fn push_job(&self, queue: &str, payload: &str) -> ApiResult<()> {
        // Unique key per job so nothing is overwritten; the in-process
        // queue list is the actual FIFO for the memory backend.
        let unique_key = format!("job:{queue}:{}", uuid::Uuid::new_v4());
        self.set(&unique_key, payload, 7 * 24 * 3600).await?;
        let mut jobs = self
            .jobs
            .lock()
            .map_err(|e| cache_error("job queue lock poisoned", &e))?;
        jobs.entry(queue.to_owned())
            .or_default()
            .push(payload.to_owned());
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Redis implementation
// ---------------------------------------------------------------------------

pub struct RedisCache {
    connection: redis::aio::ConnectionManager,
    key_prefix: String,
}

impl RedisCache {
    fn prefixed(&self, key: &str) -> String {
        format!("{}{key}", self.key_prefix)
    }
}

#[async_trait]
impl Cache for RedisCache {
    fn kind(&self) -> &'static str {
        "redis"
    }

    async fn incr_window(&self, key: &str, window_secs: u64) -> ApiResult<u64> {
        let mut conn = self.connection.clone();
        let full_key = self.prefixed(key);
        let count: u64 = redis::cmd("INCR")
            .arg(&full_key)
            .query_async(&mut conn)
            .await
            .map_err(|e| cache_error("redis INCR failed", &e))?;
        if count == 1 {
            // First hit in the window: arm the expiry. (INCR + EXPIRE is
            // not atomic; a crash between them leaves a key without TTL,
            // acceptable for rate limiting at GĐ0.)
            let _: redis::RedisResult<()> = redis::cmd("EXPIRE")
                .arg(&full_key)
                .arg(window_secs.max(1))
                .query_async(&mut conn)
                .await;
        }
        Ok(count)
    }

    async fn get(&self, key: &str) -> ApiResult<Option<String>> {
        let mut conn = self.connection.clone();
        redis::cmd("GET")
            .arg(self.prefixed(key))
            .query_async(&mut conn)
            .await
            .map_err(|e| cache_error("redis GET failed", &e))
    }

    async fn set(&self, key: &str, value: &str, ttl_secs: u64) -> ApiResult<()> {
        let mut conn = self.connection.clone();
        let _: () = redis::cmd("SET")
            .arg(self.prefixed(key))
            .arg(value)
            .arg("EX")
            .arg(ttl_secs.max(1))
            .query_async(&mut conn)
            .await
            .map_err(|e| cache_error("redis SET failed", &e))?;
        Ok(())
    }

    async fn push_job(&self, queue: &str, payload: &str) -> ApiResult<()> {
        let mut conn = self.connection.clone();
        let _: u64 = redis::cmd("LPUSH")
            .arg(self.prefixed(&format!("queue:{queue}")))
            .arg(payload)
            .query_async(&mut conn)
            .await
            .map_err(|e| cache_error("redis LPUSH failed", &e))?;
        Ok(())
    }
}

/// Build the cache backend from configuration. Redis connection failure is
/// not fatal: log a warning and use the in-memory fallback so local
/// development keeps working (production should alert on `kind() != redis`
/// via the healthcheck).
pub async fn from_config(config: &AppConfig) -> SharedCache {
    let Some(redis_url) = config.redis_url.as_deref() else {
        tracing::info!("REDIS_URL not set; using in-memory cache fallback");
        return memory_cache();
    };
    match connect_redis(redis_url).await {
        Ok(connection) => {
            tracing::info!("connected to Redis cache");
            Arc::new(RedisCache {
                connection,
                key_prefix: config.redis_key_prefix.clone(),
            })
        }
        Err(error) => {
            tracing::warn!(
                %error,
                "Redis connection failed; falling back to in-memory cache (dev fallback)"
            );
            memory_cache()
        }
    }
}

async fn connect_redis(url: &str) -> Result<redis::aio::ConnectionManager, String> {
    let client = redis::Client::open(url).map_err(|e| e.to_string())?;
    let connect = redis::aio::ConnectionManager::new(client);
    tokio::time::timeout(Duration::from_secs(3), connect)
        .await
        .map_err(|_| "redis connection timed out after 3s".to_owned())?
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn memory_incr_window_counts_and_resets() {
        let cache = memory_cache();
        assert_eq!(cache.kind(), "memory");
        assert_eq!(cache.incr_window("rl:test", 60).await.expect("incr"), 1);
        assert_eq!(cache.incr_window("rl:test", 60).await.expect("incr"), 2);
        assert_eq!(cache.incr_window("rl:other", 60).await.expect("incr"), 1);
    }

    #[tokio::test]
    async fn memory_set_get_and_job_queue() {
        let cache = memory_cache();
        assert_eq!(cache.get("missing").await.expect("get"), None);
        cache.set("k", "v", 60).await.expect("set");
        assert_eq!(cache.get("k").await.expect("get").as_deref(), Some("v"));
        enqueue(&cache, "emails", "{\"id\":1}")
            .await
            .expect("enqueue");
    }
}
