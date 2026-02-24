use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Redirect};

use crate::errors::ApiError;
use crate::state::AppState;

/// Redirect to the destination URL for a tracked QR code
#[utoipa::path(
    get,
    path = "/r/{code}",
    params(
        ("code" = String, Path, description = "Tracked QR code")
    ),
    responses(
        (status = 302, description = "Redirects to destination URL"),
        (status = 404, description = "Not found", body = ApiError),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "Redirect"
)]
pub async fn redirect(
    State(state): State<AppState>,
    Path(code): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let cache_key = format!("qr:dest:{}", code);

    let mut redis = state.redis.clone();
    let cached: Option<String> = redis::cmd("GET")
        .arg(&cache_key)
        .query_async(&mut redis)
        .await
        .map_err(|e| ApiError::internal(format!("Redis error: {}", e)))?;

    let destination = if let Some(url) = cached {
        url
    } else {
        let url = crate::db::fetch_qr_destination(&state.db, &code)
            .await
            .map_err(|e| ApiError::internal(format!("DB error: {}", e)))?
            .ok_or_else(|| ApiError::not_found("QR code not found"))?;

        let _: () = redis::cmd("SETEX")
            .arg(&cache_key)
            .arg(600)
            .arg(&url)
            .query_async(&mut redis)
            .await
            .map_err(|e| ApiError::internal(format!("Redis error: {}", e)))?;

        url
    };

    let user_agent = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let referer = headers
        .get(axum::http::header::REFERER)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let ip_hash = extract_client_ip(&headers)
        .map(|ip| hash_ip(&ip, &state.config.analytics_salt));

    let mut stream_cmd = redis::cmd("XADD");
    stream_cmd.arg(&state.config.redis_stream).arg("*").arg("code").arg(&code);

    if let Some(value) = ip_hash.as_deref() {
        stream_cmd.arg("ip_hash").arg(value);
    }
    if let Some(value) = user_agent.as_deref() {
        stream_cmd.arg("user_agent").arg(value);
    }
    if let Some(value) = referer.as_deref() {
        stream_cmd.arg("referer").arg(value);
    }

    let _: () = stream_cmd
        .query_async(&mut redis)
        .await
        .map_err(|e| ApiError::internal(format!("Redis error: {}", e)))?;

    Ok(Redirect::temporary(&destination))
}

fn hash_ip(ip: &str, salt: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(ip.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn extract_client_ip(headers: &HeaderMap) -> Option<String> {
    if let Some(value) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        return value
            .split(',')
            .next()
            .map(|s| s.trim().to_string());
    }

    headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
}
