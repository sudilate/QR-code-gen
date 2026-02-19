use axum::http::header;
use axum::response::IntoResponse;
use axum::Json;

use crate::errors::ApiError;
use crate::models::BulkApiRequest;

/// Generate multiple QR codes and return as a ZIP archive
#[utoipa::path(
    post,
    path = "/api/bulk",
    request_body = BulkApiRequest,
    responses(
        (status = 200, description = "ZIP archive of QR codes", content_type = "application/zip"),
        (status = 400, description = "Invalid request", body = ApiError),
        (status = 429, description = "Rate limit exceeded", body = ApiError),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "Bulk"
)]
pub async fn bulk_generate(
    Json(request): Json<BulkApiRequest>,
) -> Result<impl IntoResponse, ApiError> {
    // Convert API types to core types
    let core_items: Vec<qr_core::BulkItem> = request
        .items
        .into_iter()
        .map(|item| qr_core::BulkItem {
            name: item.name,
            request: qr_core::GenerateRequest {
                content: item.content.into(),
                format: item.format.into(),
                error_correction: item.error_correction.into(),
                style: item.style.into(),
            },
        })
        .collect();

    let bulk_request = qr_core::BulkRequest { items: core_items };
    let zip_data = qr_core::bulk::generate_bulk(&bulk_request)?;

    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"qrcodes.zip\"".to_string(),
            ),
        ],
        zip_data,
    ))
}
