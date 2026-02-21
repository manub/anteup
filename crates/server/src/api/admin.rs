use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use anteup_engine::types::{Chips, TableConfig, TableId};

use crate::app_state::AppState;
use crate::table_handle::TableHandle;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

/// POST /api/admin/login
pub async fn admin_login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    if req.password != state.config.admin_password {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "invalid_credentials",
                "message": "Invalid admin password"
            })),
        )
            .into_response();
    }

    let claims = Claims {
        sub: "admin".to_string(),
        exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
    };

    match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    ) {
        Ok(token) => (
            StatusCode::OK,
            Json(serde_json::json!(LoginResponse { token })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "token_error",
                "message": "Failed to generate token"
            })),
        )
            .into_response(),
    }
}

/// Validate admin JWT from Authorization header.
pub fn validate_admin_token(
    token: &str,
    jwt_secret: &str,
) -> Result<Claims, jsonwebtoken::errors::Error> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(token_data.claims)
}

/// Admin auth extractor middleware
pub async fn require_admin(
    State(state): State<AppState>,
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> impl IntoResponse {
    let auth_header = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string());

    match auth_header {
        Some(token) => {
            match validate_admin_token(&token, &state.config.jwt_secret) {
                Ok(_) => next.run(req).await.into_response(),
                Err(_) => (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({
                        "error": "invalid_token",
                        "message": "Invalid or expired admin token"
                    })),
                )
                    .into_response(),
            }
        }
        None => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "missing_token",
                "message": "Admin authentication required"
            })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
pub struct CreateTableRequest {
    #[serde(default = "default_small_blind")]
    pub small_blind: u64,
    #[serde(default = "default_big_blind")]
    pub big_blind: u64,
    #[serde(default = "default_min_buy_in")]
    pub min_buy_in: u64,
    #[serde(default = "default_max_buy_in")]
    pub max_buy_in: u64,
    #[serde(default = "default_max_players")]
    pub max_players: u8,
    #[serde(default = "default_action_timeout")]
    pub action_timeout_ms: u64,
}

fn default_small_blind() -> u64 { 50 }
fn default_big_blind() -> u64 { 100 }
fn default_min_buy_in() -> u64 { 2000 }
fn default_max_buy_in() -> u64 { 20000 }
fn default_max_players() -> u8 { 9 }
fn default_action_timeout() -> u64 { 30000 }

/// POST /api/admin/tables
pub async fn create_table(
    State(state): State<AppState>,
    Json(req): Json<CreateTableRequest>,
) -> impl IntoResponse {
    let table_id = TableId::new();
    let config = TableConfig {
        small_blind: Chips(req.small_blind),
        big_blind: Chips(req.big_blind),
        min_buy_in: Chips(req.min_buy_in),
        max_buy_in: Chips(req.max_buy_in),
        max_players: req.max_players,
        action_timeout_ms: req.action_timeout_ms,
    };

    let handle = TableHandle::spawn(table_id, config.clone());
    state.tables.insert(table_id, handle);

    tracing::info!(table_id = %table_id, "Table created");

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "table_id": table_id,
            "config": config,
        })),
    )
        .into_response()
}

#[derive(Serialize)]
struct TableInfo {
    table_id: TableId,
    config: TableConfig,
}

/// GET /api/admin/tables
pub async fn list_tables(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let tables: Vec<serde_json::Value> = state.tables.iter().map(|entry| {
        serde_json::json!({
            "table_id": entry.key(),
            "config": entry.value().config,
        })
    }).collect();

    Json(serde_json::json!({ "tables": tables }))
}

/// DELETE /api/admin/tables/:id
pub async fn delete_table(
    State(state): State<AppState>,
    axum::extract::Path(table_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let table_id: uuid::Uuid = match table_id.parse() {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "invalid_id",
                    "message": "Invalid table ID"
                })),
            )
                .into_response();
        }
    };

    let table_id = TableId(table_id);

    match state.tables.remove(&table_id) {
        Some((_, handle)) => {
            let _ = handle.command_tx.send(crate::table_actor::TableCommand::Shutdown).await;
            tracing::info!(table_id = %table_id, "Table deleted");
            StatusCode::NO_CONTENT.into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "not_found",
                "message": "Table not found"
            })),
        )
            .into_response(),
    }
}

/// GET /api/admin/bots
pub async fn list_bots(
    State(state): State<AppState>,
) -> impl IntoResponse {
    match crate::db::bots::list_bots(&state.db).await {
        Ok(bots) => Json(serde_json::json!({ "bots": bots })).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to list bots");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to list bots"
            }))).into_response()
        }
    }
}

/// DELETE /api/admin/bots/:id
pub async fn deactivate_bot(
    State(state): State<AppState>,
    axum::extract::Path(bot_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    match crate::db::bots::deactivate_bot(&state.db, &bot_id).await {
        Ok(true) => {
            tracing::info!(bot_id = %bot_id, "Bot deactivated");
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(false) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "not_found",
            "message": "Bot not found or already deactivated"
        }))).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to deactivate bot");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to deactivate bot"
            }))).into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct UpdateBotRequest {
    pub status: String,
}

/// PATCH /api/admin/bots/:id
pub async fn update_bot(
    State(state): State<AppState>,
    axum::extract::Path(bot_id): axum::extract::Path<String>,
    Json(req): Json<UpdateBotRequest>,
) -> impl IntoResponse {
    let valid_statuses = ["active", "banned", "deactivated"];
    if !valid_statuses.contains(&req.status.as_str()) {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": "invalid_status",
            "message": format!("Status must be one of: {}", valid_statuses.join(", "))
        }))).into_response();
    }

    match crate::db::bots::update_bot_status(&state.db, &bot_id, &req.status).await {
        Ok(true) => {
            tracing::info!(bot_id = %bot_id, status = %req.status, "Bot status updated");
            Json(serde_json::json!({ "status": req.status })).into_response()
        }
        Ok(false) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "not_found",
            "message": "Bot not found"
        }))).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "Failed to update bot");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "internal_error",
                "message": "Failed to update bot"
            }))).into_response()
        }
    }
}
