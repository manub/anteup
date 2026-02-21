use serde::Serialize;
use thiserror::Error;

use crate::types::Chips;

/// Errors that occur during game play. These are expected errors
/// sent back to bots as JSON error responses.
#[derive(Debug, Clone, Error, Serialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum GameError {
    #[error("not your turn")]
    NotYourTurn,

    #[error("invalid action: {reason}")]
    InvalidAction { reason: String },

    #[error("insufficient chips: need {required}, have {available}")]
    InsufficientChips { required: Chips, available: Chips },

    #[error("bet too small: minimum is {minimum}")]
    BetTooSmall { minimum: Chips },

    #[error("table is full")]
    TableFull,

    #[error("not seated at this table")]
    NotSeated,

    #[error("already seated at this table")]
    AlreadySeated,

    #[error("invalid buy-in: must be between {min} and {max}")]
    InvalidBuyIn { min: Chips, max: Chips },

    #[error("hand number mismatch")]
    HandNumberMismatch,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_serialization() {
        let err = GameError::InsufficientChips {
            required: Chips(500),
            available: Chips(200),
        };
        let json = serde_json::to_string(&err).unwrap();
        assert!(json.contains("\"error\":\"insufficient_chips\""));
    }

    #[test]
    fn error_display() {
        let err = GameError::TableFull;
        assert_eq!(err.to_string(), "table is full");
    }
}
