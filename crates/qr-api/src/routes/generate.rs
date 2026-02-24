use axum::extract::State;
use axum::http::{header, HeaderName};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rand::distr::Alphanumeric;
use rand::Rng;
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::GenerateApiRequest;
use crate::models::TrackedQrResponse;
use crate::state::AppState;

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
    State(state): State<AppState>,
    Json(request): Json<GenerateApiRequest>,
) -> Result<Response, ApiError> {
    if request.track {
        return generate_tracked_qr(state, request).await;
    }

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
    ).into_response())
}

async fn generate_tracked_qr(
    state: AppState,
    request: GenerateApiRequest,
) -> Result<Response, ApiError> {
    let destination = match request.content {
        crate::models::ApiQrContent::Url(url) => url,
        _ => return Err(ApiError::bad_request("Tracked QR requires URL content")),
    };

    let code = create_tracked_code(&state, &destination).await?;

    let redirect_url = format!("{}/r/{}", state.config.public_base_url.trim_end_matches('/'), code);

    let core_request = qr_core::GenerateRequest {
        content: qr_core::QrContent::Url(redirect_url.clone()),
        format: request.format.into(),
        error_correction: request.error_correction.into(),
        style: request.style.into(),
    };

    let result = qr_core::generator::generate(&core_request)?;

    let payload = TrackedQrResponse {
        code,
        redirect_url,
    };

    Ok((
        [
            (header::CONTENT_TYPE, result.content_type),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"qrcode.{}\"", result.extension),
            ),
            (HeaderName::from_static("x-qr-code"), payload.code),
            (HeaderName::from_static("x-redirect-url"), payload.redirect_url),
        ],
        result.data,
    ).into_response())
}

fn generate_code(length: usize) -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

async fn create_tracked_code(state: &AppState, destination: &str) -> Result<String, ApiError> {
    for _ in 0..5 {
        let code = generate_code(8);
        let id = Uuid::new_v4();

        match crate::db::insert_qr_code(&state.db, id, &code, destination).await {
            Ok(_) => return Ok(code),
            Err(err) => {
                if is_unique_violation(&err) {
                    continue;
                }
                return Err(ApiError::internal(format!("DB error: {}", err)));
            }
        }
    }

    Err(ApiError::internal("Failed to allocate unique code"))
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    if let sqlx::Error::Database(db_err) = err {
        return db_err.code().as_deref() == Some("23505");
    }
    false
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
    State(state): State<AppState>,
    Json(request): Json<GenerateApiRequest>,
) -> Result<Response, ApiError> {
    use base64::Engine;

    if request.track {
        return generate_tracked_qr_base64(state, request).await;
    }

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
    })).into_response())
}

async fn generate_tracked_qr_base64(
    state: AppState,
    request: GenerateApiRequest,
) -> Result<Response, ApiError> {
    use base64::Engine;

    let destination = match request.content {
        crate::models::ApiQrContent::Url(url) => url,
        _ => return Err(ApiError::bad_request("Tracked QR requires URL content")),
    };

    let code = create_tracked_code(&state, &destination).await?;

    let redirect_url = format!("{}/r/{}", state.config.public_base_url.trim_end_matches('/'), code);

    let core_request = qr_core::GenerateRequest {
        content: qr_core::QrContent::Url(redirect_url.clone()),
        format: request.format.into(),
        error_correction: request.error_correction.into(),
        style: request.style.into(),
    };

    let result = qr_core::generator::generate(&core_request)?;

    let b64 = base64::engine::general_purpose::STANDARD.encode(&result.data);
    let data_uri = format!("data:{};base64,{}", result.content_type, b64);

    Ok(Json(crate::models::TrackedQrBase64Response {
        code,
        redirect_url,
        image: b64,
        data_uri,
        content_type: result.content_type,
        size_bytes: result.data.len(),
    }).into_response())
}
