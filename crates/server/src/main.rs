mod api;
mod app_state;
mod config;
mod db;
mod table_actor;
mod table_handle;
mod ws;

use axum::middleware as axum_mw;
use axum::routing::{delete, get, post};
use axum::Router;
use tracing_subscriber::EnvFilter;

use crate::app_state::AppState;
use crate::config::ServerConfig;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = ServerConfig::from_env();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::new(&config.log_level)
        }))
        .init();

    tracing::info!("Starting AnteUp server on {}", config.addr);

    let db = sqlx::SqlitePool::connect(&format!("sqlite:{}?mode=rwc", config.db_path)).await?;
    sqlx::migrate!("src/db/migrations").run(&db).await?;

    let state = AppState::new(db, config.clone());

    // Admin routes (JWT protected)
    let admin_routes = Router::new()
        .route("/tables", post(api::admin::create_table))
        .route("/tables", get(api::admin::list_tables))
        .route("/tables/{id}", delete(api::admin::delete_table))
        .layer(axum_mw::from_fn_with_state(state.clone(), api::admin::require_admin));

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/bots/register", post(api::bot::register_bot))
        .route("/api/admin/login", post(api::admin::admin_login))
        .nest("/api/admin", admin_routes)
        .route("/ws/play", get(ws::bot_session::ws_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.addr).await?;
    tracing::info!("AnteUp server listening on {}", config.addr);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
