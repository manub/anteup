use std::collections::HashMap;

use anteup_engine::action::PlayerAction;
use anteup_engine::error::GameError;
use anteup_engine::game::Game;
use anteup_engine::hand::HandEvent;
use anteup_engine::protocol::{PlayerInfo, ServerMessage, WinnerInfo};
use anteup_engine::types::*;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{timeout, Duration};

/// Commands sent to the table actor.
pub enum TableCommand {
    Join {
        bot_id: BotId,
        name: String,
        buy_in: Chips,
        ws_tx: mpsc::UnboundedSender<ServerMessage>,
        reply: oneshot::Sender<Result<SeatIndex, GameError>>,
    },
    Leave {
        bot_id: BotId,
    },
    Action {
        bot_id: BotId,
        hand_number: u64,
        action: PlayerAction,
        reply: oneshot::Sender<Result<(), GameError>>,
    },
    Shutdown,
}

/// Per-bot connection info within the table actor.
struct BotConnection {
    bot_id: BotId,
    name: String,
    ws_tx: mpsc::UnboundedSender<ServerMessage>,
}

/// Run the table actor loop.
pub async fn table_loop(
    table_id: TableId,
    config: TableConfig,
    mut rx: mpsc::Receiver<TableCommand>,
) {
    let mut game = Game::new(table_id, config.clone());
    let mut connections: HashMap<BotId, BotConnection> = HashMap::new();
    let action_timeout = Duration::from_millis(config.action_timeout_ms);

    tracing::info!(table_id = %table_id, "Table actor started");

    loop {
        // If a hand is in progress and waiting for an action, use timeout
        if let Some(ref hand) = game.current_hand {
            if let Some(actor_seat) = hand.current_actor() {
                // Find the bot at that seat
                let actor_bot = hand.seats.iter()
                    .find(|s| s.seat == actor_seat)
                    .map(|s| s.bot_id);

                if let Some(bot_id) = actor_bot {
                    // Wait for action with timeout
                    match timeout(action_timeout, rx.recv()).await {
                        Ok(Some(cmd)) => {
                            handle_command(
                                cmd,
                                &mut game,
                                &mut connections,
                                table_id,
                                &config,
                            ).await;
                        }
                        Ok(None) => {
                            tracing::info!(table_id = %table_id, "Command channel closed, shutting down");
                            break;
                        }
                        Err(_) => {
                            // Timeout: auto-fold (or auto-check if valid)
                            tracing::info!(
                                table_id = %table_id,
                                bot_id = %bot_id,
                                "Action timeout, auto-folding"
                            );

                            let action = if let Some(ref hand) = game.current_hand {
                                if let Some(valid) = hand.valid_actions() {
                                    if valid.can_check {
                                        PlayerAction::Check
                                    } else {
                                        PlayerAction::Fold
                                    }
                                } else {
                                    PlayerAction::Fold
                                }
                            } else {
                                continue;
                            };

                            game.record_timeout(bot_id);
                            match game.apply_action(bot_id, action) {
                                Ok(events) => {
                                    broadcast_events(&events, &game, &connections, table_id);
                                    if game.current_hand.as_ref().map_or(false, |h| h.is_complete()) {
                                        game.finish_hand();
                                        try_start_hand(&mut game, &connections, table_id);
                                    }
                                }
                                Err(e) => {
                                    tracing::error!(error = %e, "Failed to apply timeout action");
                                }
                            }

                            // Check if bot should be auto-removed
                            if let Some(player) = game.players.iter().find(|p| p.bot_id == bot_id) {
                                if player.sitting_out {
                                    tracing::info!(bot_id = %bot_id, "Auto-removing bot after 3 timeouts");
                                    let _ = game.remove_player(bot_id);
                                    connections.remove(&bot_id);
                                }
                            }
                        }
                    }
                    continue;
                }
            }
        }

        // No action pending, just wait for commands
        match rx.recv().await {
            Some(cmd) => {
                let should_shutdown = matches!(cmd, TableCommand::Shutdown);
                handle_command(cmd, &mut game, &mut connections, table_id, &config).await;
                if should_shutdown {
                    break;
                }
            }
            None => {
                tracing::info!(table_id = %table_id, "Command channel closed, shutting down");
                break;
            }
        }
    }

    tracing::info!(table_id = %table_id, "Table actor stopped");
}

async fn handle_command(
    cmd: TableCommand,
    game: &mut Game,
    connections: &mut HashMap<BotId, BotConnection>,
    table_id: TableId,
    config: &TableConfig,
) {
    match cmd {
        TableCommand::Join { bot_id, name, buy_in, ws_tx, reply } => {
            match game.seat_player(bot_id, name.clone(), buy_in) {
                Ok(seat) => {
                    let stack = game.players.iter()
                        .find(|p| p.bot_id == bot_id)
                        .map(|p| p.stack)
                        .unwrap_or(buy_in);

                    connections.insert(bot_id, BotConnection {
                        bot_id,
                        name: name.clone(),
                        ws_tx: ws_tx.clone(),
                    });

                    // Send seat assignment
                    let _ = ws_tx.send(ServerMessage::SeatAssigned {
                        table_id,
                        seat,
                        stack,
                    });

                    let _ = reply.send(Ok(seat));

                    tracing::info!(
                        table_id = %table_id,
                        bot_id = %bot_id,
                        name = %name,
                        seat = seat,
                        "Bot joined table"
                    );

                    // Try to start a hand if enough players
                    try_start_hand(game, connections, table_id);
                }
                Err(e) => {
                    let _ = reply.send(Err(e));
                }
            }
        }
        TableCommand::Leave { bot_id } => {
            match game.remove_player(bot_id) {
                Ok(_stack) => {
                    connections.remove(&bot_id);
                    tracing::info!(
                        table_id = %table_id,
                        bot_id = %bot_id,
                        "Bot left table"
                    );
                }
                Err(e) => {
                    tracing::warn!(error = %e, "Failed to remove bot");
                }
            }
        }
        TableCommand::Action { bot_id, hand_number, action, reply } => {
            // Validate hand number
            if let Some(ref hand) = game.current_hand {
                if hand.hand_number != hand_number {
                    let _ = reply.send(Err(GameError::HandNumberMismatch));
                    return;
                }
            } else {
                let _ = reply.send(Err(GameError::InvalidAction {
                    reason: "No hand in progress".to_string(),
                }));
                return;
            }

            game.reset_timeout(bot_id);
            match game.apply_action(bot_id, action) {
                Ok(events) => {
                    broadcast_events(&events, game, connections, table_id);
                    let _ = reply.send(Ok(()));

                    if game.current_hand.as_ref().map_or(false, |h| h.is_complete()) {
                        game.finish_hand();
                        try_start_hand(game, connections, table_id);
                    }
                }
                Err(e) => {
                    let _ = reply.send(Err(e));
                }
            }
        }
        TableCommand::Shutdown => {
            tracing::info!(table_id = %table_id, "Table shutting down");
        }
    }
}

fn try_start_hand(
    game: &mut Game,
    connections: &HashMap<BotId, BotConnection>,
    table_id: TableId,
) {
    if !game.can_start_hand() {
        return;
    }

    let events = match game.start_hand(None) {
        Some(events) => events,
        None => return,
    };

    let hand = game.current_hand.as_ref().unwrap();

    // Send hand_start to each player with their private cards
    for seat in &hand.seats {
        if let Some(conn) = connections.get(&seat.bot_id) {
            let players: Vec<PlayerInfo> = hand.seats.iter().map(|s| PlayerInfo {
                seat: s.seat,
                name: s.name.clone(),
                stack: s.stack,
            }).collect();

            if let Some(cards) = seat.hole_cards {
                let _ = conn.ws_tx.send(ServerMessage::HandStart {
                    hand_id: hand.hand_id,
                    hand_number: hand.hand_number,
                    your_cards: cards,
                    dealer_seat: hand.seats[hand.dealer_idx].seat,
                    players,
                });
            }
        }
    }

    // Send action request to current actor
    send_action_request(game, connections);
}

fn send_action_request(
    game: &Game,
    connections: &HashMap<BotId, BotConnection>,
) {
    let hand = match &game.current_hand {
        Some(h) => h,
        None => return,
    };

    let actor_seat = match hand.current_actor() {
        Some(s) => s,
        None => return,
    };

    let actor_state = match hand.seats.iter().find(|s| s.seat == actor_seat) {
        Some(s) => s,
        None => return,
    };

    let valid = match hand.valid_actions() {
        Some(v) => v,
        None => return,
    };

    if let Some(conn) = connections.get(&actor_state.bot_id) {
        let _ = conn.ws_tx.send(ServerMessage::ActionRequest {
            hand_number: hand.hand_number,
            street: hand.street,
            pot: hand.pot_total(),
            community_cards: hand.community_cards.clone(),
            current_bet: hand.current_bet,
            your_current_bet: actor_state.street_bet,
            your_stack: actor_state.stack,
            min_raise: valid.min_raise,
            valid_actions: valid.action_names().iter().map(|s| s.to_string()).collect(),
            timeout_ms: game.config.action_timeout_ms,
        });
    }
}

fn broadcast_events(
    events: &[HandEvent],
    game: &Game,
    connections: &HashMap<BotId, BotConnection>,
    _table_id: TableId,
) {
    for event in events {
        match event {
            HandEvent::ActionApplied { seat, action, amount, pot } => {
                let action_str = match action {
                    PlayerAction::Fold => "fold",
                    PlayerAction::Check => "check",
                    PlayerAction::Call => "call",
                    PlayerAction::Bet { .. } => "bet",
                    PlayerAction::Raise { .. } => "raise",
                    PlayerAction::AllIn => "all_in",
                };
                let msg = ServerMessage::PlayerActed {
                    hand_number: game.current_hand.as_ref().map(|h| h.hand_number).unwrap_or(0),
                    seat: *seat,
                    action: action_str.to_string(),
                    amount: *amount,
                    pot: *pot,
                };
                broadcast_to_all(&msg, connections);
            }
            HandEvent::StreetAdvanced { street, cards } => {
                let msg = ServerMessage::CommunityCards {
                    hand_number: game.current_hand.as_ref().map(|h| h.hand_number).unwrap_or(0),
                    street: *street,
                    cards: cards.clone(),
                };
                broadcast_to_all(&msg, connections);
            }
            HandEvent::HandComplete { winners } => {
                let hand = game.current_hand.as_ref().unwrap();
                for (_, conn) in connections {
                    let your_stack = hand.seats.iter()
                        .find(|s| s.bot_id == conn.bot_id)
                        .map(|s| s.stack)
                        .unwrap_or(Chips::ZERO);

                    let winner_infos: Vec<WinnerInfo> = winners.iter().map(|w| WinnerInfo {
                        seat: w.seat,
                        amount_won: w.amount_won,
                        hand_description: w.hand_description.clone(),
                        cards: w.hole_cards,
                    }).collect();

                    let _ = conn.ws_tx.send(ServerMessage::HandResult {
                        hand_number: hand.hand_number,
                        winners: winner_infos,
                        your_stack,
                    });
                }
            }
            HandEvent::BlindsPosted { .. } | HandEvent::CardsDealt => {
                // These are handled by hand_start message
            }
        }
    }

    // If hand is still in progress, send action request to current actor
    if game.current_hand.as_ref().map_or(false, |h| !h.is_complete()) {
        send_action_request(game, connections);
    }
}

fn broadcast_to_all(msg: &ServerMessage, connections: &HashMap<BotId, BotConnection>) {
    for (_, conn) in connections {
        // Clone and send; ignore errors (bot may have disconnected)
        let _ = conn.ws_tx.send(msg.clone());
    }
}
