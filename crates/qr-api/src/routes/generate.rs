use axum::http::header;
use axum::response::IntoResponse;
use axum::Json;

use crate::errors::ApiError;
use crate::models::GenerateApiRequest;

/// Generate a single QR code
#[utoipa::path(
    post,
    path = "/api/generate",
    request_body = GenerateApiRequest,
    responses(
        (status = 200, description = "QR code image", content_type = "application/octet-stream"),
        (status = 400, description = "Invalid request", body = ApiError),
        (status = 429, description = "Rate limit exceeded", body = ApiError),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "QR Code"
)]
pub async fn generate_qr(
    Json(request): Json<GenerateApiRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let core_request = qr_core::GenerateRequest {
        content: request.content.into(),
        format: request.format.into(),
        error_correction: request.error_correction.into(),
        style: request.style.into(),
    };

    let result = qr_core::generator::generate(&core_request)?;

    Ok((
        [
            (header::CONTENT_TYPE, result.content_type),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"qrcode.{}\"", result.extension),
            ),
        ],
        result.data,
    ))
}

/// Generate a single QR code and return as base64 JSON
#[utoipa::path(
    post,
    path = "/api/generate/base64",
    request_body = GenerateApiRequest,
    responses(
        (status = 200, description = "QR code as base64 JSON"),
        (status = 400, description = "Invalid request", body = ApiError),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "QR Code"
)]
pub async fn generate_qr_base64(
    Json(request): Json<GenerateApiRequest>,
) -> Result<impl IntoResponse, ApiError> {
    use base64::Engine;

    let core_request = qr_core::GenerateRequest {
        content: request.content.into(),
        format: request.format.into(),
        error_correction: request.error_correction.into(),
        style: request.style.into(),
    };

    let result = qr_core::generator::generate(&core_request)?;

    let b64 = base64::engine::general_purpose::STANDARD.encode(&result.data);
    let data_uri = format!("data:{};base64,{}", result.content_type, b64);

    Ok(Json(serde_json::json!({
        "image": b64,
        "data_uri": data_uri,
        "content_type": result.content_type,
        "size_bytes": result.data.len(),
    })))
}
