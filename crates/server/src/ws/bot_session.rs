use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Query, State, WebSocketUpgrade};
use axum::response::IntoResponse;
use futures::stream::StreamExt;
use futures::SinkExt;
use serde::Deserialize;
use tokio::sync::{mpsc, oneshot};

use anteup_engine::action::PlayerAction;
use anteup_engine::protocol::{ClientMessage, ServerMessage};
use anteup_engine::types::{BotId, Chips};

use crate::api::middleware::hash_api_key;
use crate::app_state::AppState;
use crate::db;
use crate::table_actor::TableCommand;

#[derive(Deserialize)]
pub struct WsQuery {
    pub api_key: String,
}

/// GET /ws/play?api_key=...
pub async fn ws_handler(
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    // Validate API key
    let key_hash = hash_api_key(&query.api_key);
    let bot = match db::bots::find_bot_by_key_hash(&state.db, &key_hash).await {
        Ok(Some(bot)) => bot,
        Ok(None) => {
            return axum::http::StatusCode::UNAUTHORIZED.into_response();
        }
        Err(_) => {
            return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let bot_id: BotId = BotId(bot.id.parse().unwrap());
    let bot_name = bot.name.clone();

    // Check if bot is already connected
    if state.bot_connections.contains_key(&bot_id) {
        return axum::http::StatusCode::CONFLICT.into_response();
    }

    // Update last seen
    let _ = db::bots::update_last_seen(&state.db, &bot.id).await;

    ws.on_upgrade(move |socket| {
        handle_bot_session(socket, state, bot_id, bot_name)
    })
    .into_response()
}

async fn handle_bot_session(
    socket: WebSocket,
    state: AppState,
    bot_id: BotId,
    bot_name: String,
) {
    // Mark bot as connected
    state.bot_connections.insert(bot_id, ());

    tracing::info!(bot_id = %bot_id, bot_name = %bot_name, "Bot WebSocket connected");

    let (mut ws_sink, mut ws_stream) = socket.split();

    // Channel for sending messages to this bot
    let (bot_tx, mut bot_rx) = mpsc::unbounded_channel::<ServerMessage>();

    // Send welcome message
    let welcome = ServerMessage::Welcome {
        bot_id,
        server_version: "0.1.0".to_string(),
    };
    if let Ok(json) = serde_json::to_string(&welcome) {
        let _ = ws_sink.send(Message::Text(json.into())).await;
    }

    // Task: forward server messages to WebSocket
    let sink_task = tokio::spawn(async move {
        while let Some(msg) = bot_rx.recv().await {
            if let Ok(json) = serde_json::to_string(&msg) {
                if ws_sink.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    // Track which table this bot has joined
    let mut joined_table = None;

    // Process incoming messages
    while let Some(msg) = ws_stream.next().await {
        let msg = match msg {
            Ok(Message::Text(text)) => text,
            Ok(Message::Close(_)) => break,
            Ok(_) => continue,
            Err(_) => break,
        };

        let client_msg: ClientMessage = match serde_json::from_str(&msg) {
            Ok(m) => m,
            Err(e) => {
                let err = ServerMessage::Error {
                    code: "parse_error".to_string(),
                    message: format!("Invalid message: {}", e),
                    hand_number: None,
                };
                if let Ok(json) = serde_json::to_string(&err) {
                    let _ = bot_tx.send(err);
                }
                continue;
            }
        };

        match client_msg {
            ClientMessage::JoinTable { table_id, buy_in } => {
                // Find the table
                let table_handle = state.tables.get(&table_id);
                match table_handle {
                    Some(handle) => {
                        let (reply_tx, reply_rx) = oneshot::channel();
                        let cmd = TableCommand::Join {
                            bot_id,
                            name: bot_name.clone(),
                            buy_in,
                            ws_tx: bot_tx.clone(),
                            reply: reply_tx,
                        };
                        if handle.command_tx.send(cmd).await.is_err() {
                            let _ = bot_tx.send(ServerMessage::Error {
                                code: "table_error".to_string(),
                                message: "Table is not responding".to_string(),
                                hand_number: None,
                            });
                            continue;
                        }
                        match reply_rx.await {
                            Ok(Ok(_seat)) => {
                                joined_table = Some(table_id);
                            }
                            Ok(Err(e)) => {
                                let _ = bot_tx.send(ServerMessage::Error {
                                    code: "join_error".to_string(),
                                    message: e.to_string(),
                                    hand_number: None,
                                });
                            }
                            Err(_) => {
                                let _ = bot_tx.send(ServerMessage::Error {
                                    code: "table_error".to_string(),
                                    message: "Table did not respond".to_string(),
                                    hand_number: None,
                                });
                            }
                        }
                    }
                    None => {
                        let _ = bot_tx.send(ServerMessage::Error {
                            code: "table_not_found".to_string(),
                            message: "Table does not exist".to_string(),
                            hand_number: None,
                        });
                    }
                }
            }
            ClientMessage::LeaveTable => {
                if let Some(table_id) = joined_table.take() {
                    if let Some(handle) = state.tables.get(&table_id) {
                        let _ = handle.command_tx.send(TableCommand::Leave {
                            bot_id,
                        }).await;
                    }
                }
            }
            ClientMessage::Action { hand_number, action, amount } => {
                let table_id = match joined_table {
                    Some(id) => id,
                    None => {
                        let _ = bot_tx.send(ServerMessage::Error {
                            code: "not_seated".to_string(),
                            message: "Not seated at any table".to_string(),
                            hand_number: Some(hand_number),
                        });
                        continue;
                    }
                };

                let player_action = match parse_action(&action, amount) {
                    Some(a) => a,
                    None => {
                        let _ = bot_tx.send(ServerMessage::Error {
                            code: "invalid_action".to_string(),
                            message: format!("Unknown action: {}", action),
                            hand_number: Some(hand_number),
                        });
                        continue;
                    }
                };

                if let Some(handle) = state.tables.get(&table_id) {
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let cmd = TableCommand::Action {
                        bot_id,
                        hand_number,
                        action: player_action,
                        reply: reply_tx,
                    };
                    if handle.command_tx.send(cmd).await.is_err() {
                        let _ = bot_tx.send(ServerMessage::Error {
                            code: "table_error".to_string(),
                            message: "Table is not responding".to_string(),
                            hand_number: Some(hand_number),
                        });
                        continue;
                    }
                    match reply_rx.await {
                        Ok(Ok(())) => {
                            // Action applied successfully, events sent via broadcast
                        }
                        Ok(Err(e)) => {
                            let _ = bot_tx.send(ServerMessage::Error {
                                code: "action_error".to_string(),
                                message: e.to_string(),
                                hand_number: Some(hand_number),
                            });
                        }
                        Err(_) => {
                            let _ = bot_tx.send(ServerMessage::Error {
                                code: "table_error".to_string(),
                                message: "Table did not respond".to_string(),
                                hand_number: Some(hand_number),
                            });
                        }
                    }
                }
            }
        }
    }

    // Cleanup on disconnect
    tracing::info!(bot_id = %bot_id, "Bot WebSocket disconnected");

    if let Some(table_id) = joined_table {
        if let Some(handle) = state.tables.get(&table_id) {
            let _ = handle.command_tx.send(TableCommand::Leave { bot_id }).await;
        }
    }

    state.bot_connections.remove(&bot_id);
    sink_task.abort();
}

fn parse_action(action: &str, amount: Option<Chips>) -> Option<PlayerAction> {
    match action {
        "fold" => Some(PlayerAction::Fold),
        "check" => Some(PlayerAction::Check),
        "call" => Some(PlayerAction::Call),
        "bet" => amount.map(|a| PlayerAction::Bet { amount: a }),
        "raise" => amount.map(|a| PlayerAction::Raise { amount: a }),
        "all_in" => Some(PlayerAction::AllIn),
        _ => None,
    }
}
