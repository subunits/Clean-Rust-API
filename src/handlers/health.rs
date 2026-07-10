use axum::Json;
use serde_json::json;

/// Health check endpoint
pub async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "version": "1.0.0",
        "service": "clean-rust-api"
    }))
}
