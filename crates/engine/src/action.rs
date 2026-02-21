use serde::{Deserialize, Serialize};

use crate::types::Chips;

/// An action a player can take during a hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum PlayerAction {
    Fold,
    Check,
    Call,
    Bet { amount: Chips },
    Raise { amount: Chips },
    AllIn,
}

/// The set of valid actions a player can currently take.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidActions {
    pub can_fold: bool,
    pub can_check: bool,
    pub can_call: bool,
    pub call_amount: Chips,
    pub can_raise: bool,
    pub min_raise: Chips,
    pub max_raise: Chips,
    pub can_all_in: bool,
}

impl ValidActions {
    /// Check whether a given action is valid.
    pub fn is_valid(&self, action: &PlayerAction) -> bool {
        match action {
            PlayerAction::Fold => self.can_fold,
            PlayerAction::Check => self.can_check,
            PlayerAction::Call => self.can_call,
            PlayerAction::Bet { amount } | PlayerAction::Raise { amount } => {
                self.can_raise && *amount >= self.min_raise && *amount <= self.max_raise
            }
            PlayerAction::AllIn => self.can_all_in,
        }
    }

    /// Return a list of action type names for the protocol.
    pub fn action_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self.can_fold { names.push("fold"); }
        if self.can_check { names.push("check"); }
        if self.can_call { names.push("call"); }
        if self.can_raise { names.push("raise"); }
        if self.can_all_in { names.push("all_in"); }
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_actions_check_scenario() {
        let valid = ValidActions {
            can_fold: true,
            can_check: true,
            can_call: false,
            call_amount: Chips::ZERO,
            can_raise: true,
            min_raise: Chips(200),
            max_raise: Chips(10000),
            can_all_in: true,
        };
        assert!(valid.is_valid(&PlayerAction::Check));
        assert!(valid.is_valid(&PlayerAction::Fold));
        assert!(!valid.is_valid(&PlayerAction::Call));
        assert!(valid.is_valid(&PlayerAction::Raise { amount: Chips(200) }));
        assert!(!valid.is_valid(&PlayerAction::Raise { amount: Chips(100) }));
    }

    #[test]
    fn valid_actions_facing_bet() {
        let valid = ValidActions {
            can_fold: true,
            can_check: false,
            can_call: true,
            call_amount: Chips(100),
            can_raise: true,
            min_raise: Chips(200),
            max_raise: Chips(5000),
            can_all_in: true,
        };
        assert!(!valid.is_valid(&PlayerAction::Check));
        assert!(valid.is_valid(&PlayerAction::Call));
        assert!(valid.is_valid(&PlayerAction::Fold));
    }

    #[test]
    fn action_serialization() {
        let action = PlayerAction::Raise { amount: Chips(500) };
        let json = serde_json::to_string(&action).unwrap();
        assert!(json.contains("\"action\":\"raise\""));
        assert!(json.contains("\"amount\":500"));
    }
}
