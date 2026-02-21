pub mod api;
pub mod app_state;
pub mod config;
pub mod db;
pub mod table_actor;
pub mod table_handle;
pub mod ws;

use axum::middleware as axum_mw;
use axum::routing::{delete, get, patch, post};
use axum::Router;

use crate::app_state::AppState;

/// Build the application router. Used by main.rs and integration tests.
pub fn build_router(state: AppState) -> Router {
    // Admin routes (JWT protected)
    let admin_routes = Router::new()
        .route("/tables", post(api::admin::create_table))
        .route("/tables", get(api::admin::list_tables))
        .route("/tables/{id}", delete(api::admin::delete_table))
        .route("/bots", get(api::admin::list_bots))
        .route("/bots/{id}", delete(api::admin::deactivate_bot))
        .route("/bots/{id}", patch(api::admin::update_bot))
        .route("/hands", get(api::stats::list_hands))
        .route("/hands/{id}", get(api::stats::get_hand))
        .layer(axum_mw::from_fn_with_state(state.clone(), api::admin::require_admin));

    Router::new()
        .route("/api/health", get(health))
        .route("/api/bots/register", post(api::bot::register_bot))
        .route("/api/admin/login", post(api::admin::admin_login))
        .route("/api/leaderboard", get(api::stats::leaderboard))
        .route("/api/stats/bot/{id}", get(api::stats::bot_stats))
        .nest("/api/admin", admin_routes)
        .route("/ws/play", get(ws::bot_session::ws_handler))
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}
