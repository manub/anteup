mod api;
mod app_state;
mod config;
mod db;
mod table_handle;

use axum::routing::{get, post};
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

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/bots/register", post(api::bot::register_bot))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.addr).await?;
    tracing::info!("AnteUp server listening on {}", config.addr);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
