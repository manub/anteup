use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;

use crate::app_state::AppState;
use crate::db;

#[derive(Deserialize)]
pub struct LeaderboardQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 { 20 }

/// GET /api/leaderboard
pub async fn leaderboard(
    State(state): State<AppState>,
    Query(query): Query<LeaderboardQuery>,
) -> impl IntoResponse {
    match db::stats::get_leaderboard(&state.db, query.limit).await {
        Ok(entries) => Json(serde_json::json!({ "leaderboard": entries })).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to get leaderboard");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to get leaderboard"
            }))).into_response()
        }
    }
}

/// GET /api/stats/bot/:id
pub async fn bot_stats(
    State(state): State<AppState>,
    Path(bot_id): Path<String>,
) -> impl IntoResponse {
    match db::stats::get_bot_stats(&state.db, &bot_id).await {
        Ok(Some(stats)) => Json(serde_json::json!(stats)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "not_found",
            "message": "Bot not found"
        }))).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to get bot stats");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to get bot stats"
            }))).into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct HandsQuery {
    #[serde(default = "default_hands_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
    pub table_id: Option<String>,
    pub bot_id: Option<String>,
}

fn default_hands_limit() -> i64 { 50 }

/// GET /api/admin/hands
pub async fn list_hands(
    State(state): State<AppState>,
    Query(query): Query<HandsQuery>,
) -> impl IntoResponse {
    match db::hands::list_hands(
        &state.db,
        query.limit,
        query.offset,
        query.table_id.as_deref(),
        query.bot_id.as_deref(),
    ).await {
        Ok(hands) => Json(serde_json::json!({ "hands": hands })).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to list hands");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to list hands"
            }))).into_response()
        }
    }
}

/// GET /api/admin/hands/:id
pub async fn get_hand(
    State(state): State<AppState>,
    Path(hand_id): Path<String>,
) -> impl IntoResponse {
    match db::hands::get_hand(&state.db, &hand_id).await {
        Ok(Some(hand)) => {
            // Also get players
            let players = db::hands::get_hand_players(&state.db, &hand_id).await.unwrap_or_default();
            Json(serde_json::json!({
                "hand": hand,
                "players": players,
            })).into_response()
        }
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "not_found",
            "message": "Hand not found"
        }))).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to get hand");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to get hand"
            }))).into_response()
        }
    }
}
