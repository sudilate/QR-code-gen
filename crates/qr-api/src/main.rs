mod config;
mod db;
mod errors;
mod middleware;
mod models;
mod routes;
mod state;
mod worker;

use axum::middleware as axum_mw;
use axum::routing::{get, post};
use axum::Router;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::config::AppConfig;
use crate::state::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::health::health_check,
        routes::generate::generate_qr,
        routes::generate::generate_qr_base64,
        routes::bulk::bulk_generate,
        routes::redirect::redirect,
        routes::analytics::stats,
    ),
    components(
        schemas(
            models::GenerateApiRequest,
            models::ApiQrContent,
            models::ApiVCardData,
            models::ApiWiFiData,
            models::ApiWiFiEncryption,
            models::ApiEmailData,
            models::ApiQrStyle,
            models::ApiOutputFormat,
            models::ApiErrorCorrection,
            models::BulkApiRequest,
            models::BulkApiItem,
            models::HealthResponse,
            models::TrackedQrResponse,
            models::TrackedQrBase64Response,
            routes::analytics::QrStatsResponse,
            errors::ApiError,
        )
    ),
    tags(
        (name = "QR Code", description = "QR code generation endpoints"),
        (name = "Bulk", description = "Bulk QR code generation"),
        (name = "Health", description = "Health check endpoints"),
        (name = "Redirect", description = "QR redirect endpoints"),
        (name = "Analytics", description = "QR analytics endpoints"),
    ),
    info(
        title = "QR Code Generator API",
        version = "0.1.0",
        description = "A high-performance QR code generation API built with Rust. Supports URL, text, vCard, WiFi, and email QR code types with customizable colors, sizes, and logo embedding."
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .json()
        .init();

    // Load config
    let config = AppConfig::from_env();
    let addr = config.addr;
    let auth_enabled = config.auth_enabled;

    tracing::info!("Starting QR Code Generator API");
    tracing::info!("Listening on {}", addr);
    tracing::info!("Auth enabled: {}", auth_enabled);
    tracing::info!(
        "Rate limit: {} requests/minute",
        config.rate_limit_per_minute
    );

    let state = AppState::new(config).await;
    if let Err(err) = sqlx::migrate!("./migrations").run(&state.db).await {
        tracing::error!("Database migration failed: {}", err);
        return;
    }

    // Build CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Static file serving for the SolidJS frontend
    // In production, frontend is built to ./frontend/dist
    // Configurable via FRONTEND_DIR env var
    let frontend_dir =
        std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "./frontend/dist".to_string());

    let serve_frontend = ServeDir::new(&frontend_dir)
        .not_found_service(ServeFile::new(format!("{}/index.html", frontend_dir)));

    // Start analytics worker
    let worker_state = state.clone();
    let stream_name = worker_state.config.redis_stream.clone();
    tokio::spawn(async move {
        if let Err(err) = worker::run_analytics_worker(
            worker_state.db.clone(),
            worker_state.redis.clone(),
            stream_name,
        )
        .await
        {
            tracing::error!("Analytics worker stopped: {}", err.error);
        }
    });

    // Build router
    let app = Router::new()
        // API routes
        .route("/health", get(routes::health::health_check))
        .route("/api/generate", post(routes::generate::generate_qr))
        .route(
            "/api/generate/base64",
            post(routes::generate::generate_qr_base64),
        )
        .route("/api/bulk", post(routes::bulk::bulk_generate))
        .route("/r/{code}", get(routes::redirect::redirect))
        .route("/api/qr/{code}/stats", get(routes::analytics::stats))
        // Swagger UI
        .merge(SwaggerUi::new("/api/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        // Frontend static files (fallback for SPA routing)
        .fallback_service(serve_frontend)
        // Middleware
        .layer(axum_mw::from_fn_with_state(
            state.clone(),
            middleware::rate_limit::rate_limit_middleware,
        ))
        .layer(axum_mw::from_fn_with_state(
            state.clone(),
            middleware::auth::auth_middleware,
        ))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // Start server
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind to address");

    tracing::info!("Swagger UI available at http://{}/api/docs", addr);

    // Graceful shutdown
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("Server failed");
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install CTRL+C signal handler");
    tracing::info!("Received shutdown signal, gracefully shutting down...");
}
