use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

/// API error response
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiError {
    pub error: String,
    pub status: u16,
}

impl ApiError {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: 400,
        }
    }

    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: 401,
        }
    }

    pub fn rate_limited(retry_after: u64) -> Self {
        Self {
            error: format!("Rate limit exceeded. Retry after {} seconds.", retry_after),
            status: 429,
        }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: 404,
        }
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self {
            error: msg.into(),
            status: 500,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(self)).into_response()
    }
}

impl From<qr_core::QrError> for ApiError {
    fn from(err: qr_core::QrError) -> Self {
        match err {
            qr_core::QrError::Validation(msg) => ApiError::bad_request(msg),
            qr_core::QrError::Generation(msg) => ApiError::internal(msg),
        }
    }
}
