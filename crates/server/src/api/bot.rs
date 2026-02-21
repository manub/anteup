use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::middleware::hash_api_key;
use crate::app_state::AppState;
use crate::db;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub bot_name: String,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub bot_id: String,
    pub api_key: String,
}

fn is_valid_bot_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// POST /api/bots/register
pub async fn register_bot(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> impl IntoResponse {
    // Validate bot name
    if !is_valid_bot_name(&req.bot_name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "invalid_name",
                "message": "Bot name must be 1-32 characters, alphanumeric and underscores only"
            })),
        )
            .into_response();
    }

    // Check for duplicate name
    match db::bots::bot_name_exists(&state.db, &req.bot_name).await {
        Ok(true) => {
            return (
                StatusCode::CONFLICT,
                Json(serde_json::json!({
                    "error": "name_taken",
                    "message": "A bot with this name already exists"
                })),
            )
                .into_response();
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "internal_error",
                    "message": "Database error"
                })),
            )
                .into_response();
        }
        Ok(false) => {}
    }

    // Generate API key: 32 random bytes, base64url encoded, prefixed
    let mut key_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut key_bytes);
    let api_key = format!("anteup_{}", URL_SAFE_NO_PAD.encode(key_bytes));

    // Hash the key for storage
    let key_hash = hash_api_key(&api_key);

    // Create bot
    let bot_id = Uuid::new_v4();
    match db::bots::insert_bot(&state.db, &bot_id, &req.bot_name, &key_hash).await {
        Ok(()) => {
            tracing::info!(
                bot_id = %bot_id,
                bot_name = %req.bot_name,
                "Bot registered"
            );
            (
                StatusCode::CREATED,
                Json(serde_json::json!(RegisterResponse {
                    bot_id: bot_id.to_string(),
                    api_key,
                })),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "Failed to insert bot");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "internal_error",
                    "message": "Failed to register bot"
                })),
            )
                .into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_bot_names() {
        assert!(is_valid_bot_name("DeepBluff_v3"));
        assert!(is_valid_bot_name("bot1"));
        assert!(is_valid_bot_name("a"));
        assert!(is_valid_bot_name("my_cool_bot_123"));
    }

    #[test]
    fn invalid_bot_names() {
        assert!(!is_valid_bot_name(""));
        assert!(!is_valid_bot_name("bot with spaces"));
        assert!(!is_valid_bot_name("bot-with-dashes"));
        assert!(!is_valid_bot_name("a".repeat(33).as_str()));
        assert!(!is_valid_bot_name("bot@name"));
    }
}
