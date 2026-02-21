use serde::{Deserialize, Serialize};

use crate::card::CardDto;
use crate::types::*;

// ---- Server -> Bot messages ----

/// Messages sent from server to bot. Tagged by "type" field.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Welcome {
        bot_id: BotId,
        server_version: String,
    },
    SeatAssigned {
        table_id: TableId,
        seat: SeatIndex,
        stack: Chips,
    },
    HandStart {
        hand_id: HandId,
        hand_number: u64,
        your_cards: [CardDto; 2],
        dealer_seat: SeatIndex,
        players: Vec<PlayerInfo>,
    },
    ActionRequest {
        hand_number: u64,
        street: Street,
        pot: Chips,
        community_cards: Vec<CardDto>,
        current_bet: Chips,
        your_current_bet: Chips,
        your_stack: Chips,
        min_raise: Chips,
        valid_actions: Vec<String>,
        timeout_ms: u64,
    },
    PlayerActed {
        hand_number: u64,
        seat: SeatIndex,
        action: String,
        amount: Chips,
        pot: Chips,
    },
    CommunityCards {
        hand_number: u64,
        street: Street,
        cards: Vec<CardDto>,
    },
    HandResult {
        hand_number: u64,
        winners: Vec<WinnerInfo>,
        your_stack: Chips,
    },
    Error {
        code: String,
        message: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        hand_number: Option<u64>,
    },
}

/// Public info about a player at the table (no hole cards).
#[derive(Debug, Clone, Serialize)]
pub struct PlayerInfo {
    pub seat: SeatIndex,
    pub name: String,
    pub stack: Chips,
}

/// Info about a hand winner.
#[derive(Debug, Clone, Serialize)]
pub struct WinnerInfo {
    pub seat: SeatIndex,
    pub amount_won: Chips,
    pub hand_description: String,
    pub cards: [CardDto; 2],
}

// ---- Bot -> Server messages ----

/// Messages sent from bot to server. Tagged by "type" field.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    JoinTable {
        table_id: TableId,
        buy_in: Chips,
    },
    LeaveTable,
    Action {
        hand_number: u64,
        action: String,
        #[serde(default)]
        amount: Option<Chips>,
    },
}

// ---- PlayerView (the filtered view sent to each bot) ----
// Note: This is NOT GameState. GameState is never serialized.

/// A filtered view of the table state for a specific player.
/// Only contains information that player is allowed to see.
#[derive(Debug, Clone, Serialize)]
pub struct PlayerView {
    pub table_id: TableId,
    pub hand_id: HandId,
    pub hand_number: u64,
    pub your_seat: SeatIndex,
    pub your_cards: [CardDto; 2],
    pub your_stack: Chips,
    pub community_cards: Vec<CardDto>,
    pub pot: Chips,
    pub street: Street,
    pub dealer_seat: SeatIndex,
    pub players: Vec<PlayerInfo>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_message_welcome_serialization() {
        let msg = ServerMessage::Welcome {
            bot_id: BotId(uuid::Uuid::nil()),
            server_version: "0.1.0".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"type\":\"welcome\""));
        assert!(json.contains("\"server_version\":\"0.1.0\""));
    }

    #[test]
    fn server_message_action_request_serialization() {
        let msg = ServerMessage::ActionRequest {
            hand_number: 42,
            street: Street::Flop,
            pot: Chips(350),
            community_cards: vec![],
            current_bet: Chips(200),
            your_current_bet: Chips(100),
            your_stack: Chips(9800),
            min_raise: Chips(400),
            valid_actions: vec!["fold".into(), "call".into(), "raise".into()],
            timeout_ms: 30000,
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"type\":\"action_request\""));
        assert!(json.contains("\"street\":\"flop\""));
    }

    #[test]
    fn client_message_action_deserialization() {
        let json = r#"{"type":"action","hand_number":42,"action":"raise","amount":500}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        match msg {
            ClientMessage::Action { hand_number, action, amount } => {
                assert_eq!(hand_number, 42);
                assert_eq!(action, "raise");
                assert_eq!(amount, Some(Chips(500)));
            }
            _ => panic!("Expected Action"),
        }
    }

    #[test]
    fn client_message_join_deserialization() {
        let json = r#"{"type":"join_table","table_id":"550e8400-e29b-41d4-a716-446655440000","buy_in":10000}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        assert!(matches!(msg, ClientMessage::JoinTable { .. }));
    }

    #[test]
    fn client_message_fold_no_amount() {
        let json = r#"{"type":"action","hand_number":1,"action":"fold"}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        match msg {
            ClientMessage::Action { amount, .. } => assert_eq!(amount, None),
            _ => panic!("Expected Action"),
        }
    }
}
