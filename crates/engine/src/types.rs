use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Unique identifier for a bot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BotId(pub Uuid);

impl BotId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl fmt::Display for BotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TableId(pub Uuid);

impl TableId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl fmt::Display for TableId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HandId(pub Uuid);

impl HandId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

/// Chip amount. Always stored as integer (smallest unit).
/// Using u64 -- chips cannot be negative in the game state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
pub struct Chips(pub u64);

impl Chips {
    pub const ZERO: Chips = Chips(0);

    pub fn saturating_sub(self, other: Chips) -> Chips {
        Chips(self.0.saturating_sub(other.0))
    }

    pub fn checked_add(self, other: Chips) -> Option<Chips> {
        self.0.checked_add(other.0).map(Chips)
    }
}

impl std::ops::Add for Chips {
    type Output = Chips;
    fn add(self, rhs: Chips) -> Chips {
        Chips(self.0 + rhs.0)
    }
}

impl std::ops::AddAssign for Chips {
    fn add_assign(&mut self, rhs: Chips) {
        self.0 += rhs.0;
    }
}

impl std::ops::Sub for Chips {
    type Output = Chips;
    fn sub(self, rhs: Chips) -> Chips {
        Chips(self.0 - rhs.0)
    }
}

impl fmt::Display for Chips {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Seat index at a table (0-8 for 9-max).
pub type SeatIndex = u8;

/// Configuration for a table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableConfig {
    pub small_blind: Chips,
    pub big_blind: Chips,
    pub min_buy_in: Chips,
    pub max_buy_in: Chips,
    pub max_players: u8,
    pub action_timeout_ms: u64,
}

impl Default for TableConfig {
    fn default() -> Self {
        Self {
            small_blind: Chips(50),
            big_blind: Chips(100),
            min_buy_in: Chips(2000),
            max_buy_in: Chips(20000),
            max_players: 9,
            action_timeout_ms: 30_000,
        }
    }
}

/// Street (betting round) in a hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Street {
    Preflop,
    Flop,
    Turn,
    River,
    Showdown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chips_arithmetic() {
        let a = Chips(100);
        let b = Chips(50);
        assert_eq!(a + b, Chips(150));
        assert_eq!(a - b, Chips(50));
        assert_eq!(a.saturating_sub(Chips(200)), Chips::ZERO);
    }

    #[test]
    fn chips_ordering() {
        assert!(Chips(200) > Chips(100));
        assert!(Chips(0) < Chips(1));
    }

    #[test]
    fn bot_id_serialization() {
        let id = BotId::new();
        let json = serde_json::to_string(&id).unwrap();
        let parsed: BotId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn table_config_defaults() {
        let config = TableConfig::default();
        assert_eq!(config.small_blind, Chips(50));
        assert_eq!(config.big_blind, Chips(100));
        assert_eq!(config.max_players, 9);
    }
}
