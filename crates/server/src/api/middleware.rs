use axum::extract::{FromRequestParts, Query};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::app_state::AppState;
use crate::db;

/// Authenticated bot extracted from the request.
#[derive(Debug, Clone)]
pub struct AuthenticatedBot {
    pub bot_id: String,
    pub bot_name: String,
}

#[derive(Deserialize)]
struct ApiKeyQuery {
    api_key: Option<String>,
}

impl FromRequestParts<AppState> for AuthenticatedBot {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Check query parameter first, then Authorization header
        let api_key = if let Ok(Query(query)) = Query::<ApiKeyQuery>::from_request_parts(parts, state).await {
            query.api_key
        } else {
            None
        };

        let api_key = api_key.or_else(|| {
            parts
                .headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(|s| s.to_string())
        });

        let api_key = match api_key {
            Some(key) => key,
            None => {
                return Err((
                    StatusCode::UNAUTHORIZED,
                    "Missing API key. Provide via ?api_key= query param or Authorization: Bearer header",
                )
                    .into_response());
            }
        };

        if !api_key.starts_with("anteup_") {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Invalid API key format",
            )
                .into_response());
        }

        let hash = hash_api_key(&api_key);

        match db::bots::find_bot_by_key_hash(&state.db, &hash).await {
            Ok(Some(bot)) => Ok(AuthenticatedBot {
                bot_id: bot.id,
                bot_name: bot.name,
            }),
            Ok(None) => Err((
                StatusCode::UNAUTHORIZED,
                "Invalid API key",
            )
                .into_response()),
            Err(_) => Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error",
            )
                .into_response()),
        }
    }
}

/// Hash an API key with SHA-256 and return hex string.
pub fn hash_api_key(api_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let result = hasher.finalize();
    result.iter().map(|b| format!("{:02x}", b)).collect()
}
