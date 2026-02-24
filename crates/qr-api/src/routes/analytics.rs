use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::Json;

use crate::errors::ApiError;
use crate::state::AppState;

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct QrStatsResponse {
    pub code: String,
    pub total_scans: i64,
    pub unique_scans: i64,
}

/// Basic stats for a tracked QR code
#[utoipa::path(
    get,
    path = "/api/qr/{code}/stats",
    params(
        ("code" = String, Path, description = "Tracked QR code")
    ),
    responses(
        (status = 200, description = "Stats response", body = QrStatsResponse),
        (status = 404, description = "Not found", body = ApiError),
        (status = 500, description = "Internal server error", body = ApiError)
    ),
    tag = "Analytics"
)]
pub async fn stats(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let exists: Option<(String,)> = sqlx::query_as(
        "SELECT code FROM qr_codes WHERE code = $1 AND status = 'active'",
    )
    .bind(&code)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| ApiError::internal(format!("DB error: {}", e)))?;

    if exists.is_none() {
        return Err(ApiError::not_found("QR code not found"));
    }

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM qr_events_raw WHERE code = $1",
    )
    .bind(&code)
    .fetch_one(&state.db)
    .await
    .map_err(|e| ApiError::internal(format!("DB error: {}", e)))?;

    let unique: (i64,) = sqlx::query_as(
        "SELECT COUNT(DISTINCT ip_hash) FROM qr_events_raw WHERE code = $1",
    )
    .bind(&code)
    .fetch_one(&state.db)
    .await
    .map_err(|e| ApiError::internal(format!("DB error: {}", e)))?;

    Ok(Json(QrStatsResponse {
        code,
        total_scans: total.0,
        unique_scans: unique.0,
    }))
}
