use crate::config::AppConfig;
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub rate_limiter: Arc<Mutex<RateLimiter>>,
    pub db: PgPool,
    pub redis: ConnectionManager,
}

impl AppState {
    pub async fn new(config: AppConfig) -> Self {
        let db = PgPool::connect(&config.database_url)
            .await
            .expect("Failed to connect to Postgres");

        let redis_client =
            redis::Client::open(config.redis_url.clone()).expect("Invalid REDIS_URL");
        let redis = ConnectionManager::new(redis_client)
            .await
            .expect("Failed to connect to Redis");

        Self {
            rate_limiter: Arc::new(Mutex::new(RateLimiter::new(config.rate_limit_per_minute))),
            config,
            db,
            redis,
        }
    }
}

/// Simple in-memory rate limiter (per IP)
pub struct RateLimiter {
    max_per_minute: u64,
    requests: HashMap<String, Vec<Instant>>,
}

impl RateLimiter {
    pub fn new(max_per_minute: u64) -> Self {
        Self {
            max_per_minute,
            requests: HashMap::new(),
        }
    }

    /// Check if a request from the given key is allowed.
    /// Returns Ok(remaining) or Err(retry_after_secs).
    pub fn check(&mut self, key: &str) -> Result<u64, u64> {
        let now = Instant::now();
        let window = std::time::Duration::from_secs(60);

        let entries = self.requests.entry(key.to_string()).or_default();

        // Remove entries older than 1 minute
        entries.retain(|t| now.duration_since(*t) < window);

        if entries.len() as u64 >= self.max_per_minute {
            // Find when the oldest entry will expire
            let oldest = entries.first().unwrap();
            let retry_after = window
                .checked_sub(now.duration_since(*oldest))
                .unwrap_or_default()
                .as_secs()
                + 1;
            Err(retry_after)
        } else {
            entries.push(now);
            let remaining = self.max_per_minute - entries.len() as u64;
            Ok(remaining)
        }
    }
}
