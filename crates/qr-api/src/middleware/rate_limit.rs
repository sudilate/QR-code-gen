use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use std::net::SocketAddr;

use crate::errors::ApiError;
use crate::state::AppState;

/// Rate limiting middleware (per IP address)
pub async fn rate_limit_middleware(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    // Skip rate limiting for health check
    let path = request.uri().path();
    if path == "/health" || path.starts_with("/r/") {
        return Ok(next.run(request).await);
    }

    let client_ip = addr.ip().to_string();

    let check_result = {
        let mut limiter = state.rate_limiter.lock().unwrap();
        limiter.check(&client_ip)
    };

    match check_result {
        Ok(_remaining) => Ok(next.run(request).await),
        Err(retry_after) => Err(ApiError::rate_limited(retry_after)),
    }
}
