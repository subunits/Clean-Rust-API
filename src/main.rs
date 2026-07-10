mod models;
mod handlers;
mod storage;
mod error;
mod state;

use axum::{
    routing::{get, post, put, delete},
    Router,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

use state::AppState;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("clean_rust_api=debug".parse().unwrap()))
        .init();

    // Initialize application state
    let app_state = Arc::new(AppState::new());

    // Build router with all endpoints
    let app = Router::new()
        .route("/health", get(handlers::health::health_check))
        .route("/todos", post(handlers::todos::create_todo))
        .route("/todos", get(handlers::todos::list_todos))
        .route("/todos/:id", get(handlers::todos::get_todo))
        .route("/todos/:id", put(handlers::todos::update_todo))
        .route("/todos/:id", delete(handlers::todos::delete_todo))
        .with_state(app_state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    // Start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to port 3000");

    tracing::info!("🚀 Server running on http://127.0.0.1:3000");
    tracing::info!("   Health check: http://127.0.0.1:3000/health");
    tracing::info!("   API docs: See README.md for endpoint documentation");

    axum::serve(
        listener,
        app,
    )
    .await
    .expect("Server error");
}
