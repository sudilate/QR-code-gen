use axum::extract::Request;
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::ApiError;
use crate::state::AppState;

/// API key authentication middleware
pub async fn auth_middleware(
    axum::extract::State(state): axum::extract::State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    // If auth is disabled, pass through
    if !state.config.auth_enabled {
        return Ok(next.run(request).await);
    }

    // Skip auth for health check and docs
    let path = request.uri().path();
    if path == "/health"
        || path.starts_with("/api/docs")
        || path.starts_with("/swagger-ui")
        || path == "/"
        || path.starts_with("/assets")
        || path.starts_with("/r/")
    {
        return Ok(next.run(request).await);
    }

    // Extract API key from Authorization header or query param
    let api_key = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string())
        .or_else(|| {
            request
                .uri()
                .query()
                .and_then(|q| {
                    q.split('&')
                        .find(|p| p.starts_with("api_key="))
                        .map(|p| p.trim_start_matches("api_key=").to_string())
                })
        });

    match api_key {
        Some(key) if state.config.api_keys.contains(&key) => Ok(next.run(request).await),
        Some(_) => Err(ApiError::unauthorized("Invalid API key")),
        None => Err(ApiError::unauthorized(
            "Missing API key. Provide via 'Authorization: Bearer <key>' header or '?api_key=<key>' query parameter",
        )),
    }
}
