use std::env;
use std::net::SocketAddr;

/// Application configuration loaded from environment variables
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Server bind address
    pub addr: SocketAddr,

    /// API keys for authentication (comma-separated in env var)
    /// If empty, authentication is disabled
    pub api_keys: Vec<String>,

    /// Whether authentication is required
    pub auth_enabled: bool,

    /// Maximum request body size in bytes (default 10MB)
    pub max_body_size: usize,

    /// Rate limit: max requests per minute per IP
    pub rate_limit_per_minute: u64,

    /// CORS allowed origins (comma-separated, or "*" for all)
    pub cors_origins: Vec<String>,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port: u16 = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .expect("PORT must be a valid number");

        let addr: SocketAddr = format!("{}:{}", host, port)
            .parse()
            .expect("Invalid HOST:PORT combination");

        let api_keys: Vec<String> = env::var("API_KEYS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let auth_enabled = !api_keys.is_empty();

        let max_body_size: usize = env::var("MAX_BODY_SIZE")
            .unwrap_or_else(|_| "10485760".to_string()) // 10MB
            .parse()
            .expect("MAX_BODY_SIZE must be a valid number");

        let rate_limit_per_minute: u64 = env::var("RATE_LIMIT_PER_MINUTE")
            .unwrap_or_else(|_| "60".to_string())
            .parse()
            .expect("RATE_LIMIT_PER_MINUTE must be a valid number");

        let cors_origins: Vec<String> = env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "*".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        Self {
            addr,
            api_keys,
            auth_enabled,
            max_body_size,
            rate_limit_per_minute,
            cors_origins,
        }
    }
}
