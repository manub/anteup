# AnteUp Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a Rust poker bot competition server with WebSocket API and React admin GUI.

**Architecture:** Cargo workspace with two crates (`engine` for pure game logic, `server` for I/O) plus a React GUI served as static files. Actor-per-table concurrency via tokio channels. SQLite persistence.

**Tech Stack:** Rust (axum, tokio, rs_poker, sqlx, serde), React 19 + TypeScript + Vite, TanStack Query, shadcn/ui, Tailwind v4, Framer Motion.

**Design doc:** `docs/plans/2026-02-21-anteup-design.md`

---

## Phase 1: Project Scaffold & Engine Types

**Parallelizable:** No — foundational. Must complete before other phases.

### Task 1.1: Cargo Workspace Setup

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/engine/Cargo.toml`
- Create: `crates/engine/src/lib.rs`
- Create: `crates/server/Cargo.toml`
- Create: `crates/server/src/main.rs`
- Create: `.gitignore`

**Step 1: Create workspace Cargo.toml**

```toml
[workspace]
members = ["crates/engine", "crates/server"]
resolver = "2"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
tracing = "0.1"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "2"
```

**Step 2: Create engine crate Cargo.toml**

```toml
[package]
name = "anteup-engine"
version = "0.1.0"
edition = "2024"

[dependencies]
rs_poker = "4"
rand = "0.8"
serde = { workspace = true }
serde_json = { workspace = true }
uuid = { workspace = true }
chrono = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
proptest = "1"
```

**Step 3: Create server crate Cargo.toml**

```toml
[package]
name = "anteup-server"
version = "0.1.0"
edition = "2024"

[dependencies]
anteup-engine = { path = "../engine" }
axum = { version = "0.8", features = ["ws"] }
tokio = { workspace = true }
tower-http = { version = "0.6", features = ["cors", "trace", "fs"] }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
dashmap = "6"
anyhow = "1"
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite"] }
uuid = { workspace = true }
chrono = { workspace = true }
jsonwebtoken = "9"
argon2 = "0.5"
base64 = "0.22"
governor = "0.8"
sha2 = "0.10"
rand = "0.8"
futures = "0.3"
```

**Step 4: Create minimal lib.rs and main.rs**

`crates/engine/src/lib.rs`:
```rust
pub mod types;
pub mod error;
```

`crates/server/src/main.rs`:
```rust
#[tokio::main]
async fn main() {
    println!("AnteUp server starting...");
}
```

**Step 5: Create .gitignore**

```
/target
gui/node_modules
gui/dist
*.db
.env
```

**Step 6: Verify workspace compiles**

Run: `cargo build`
Expected: Compiles with no errors.

**Step 7: Commit**

```bash
git add Cargo.toml Cargo.lock crates/ .gitignore
git commit -m "feat: scaffold cargo workspace with engine and server crates"
```

---

### Task 1.2: Core Types (engine)

**Files:**
- Create: `crates/engine/src/types.rs`
- Modify: `crates/engine/src/lib.rs`

**Step 1: Write tests for newtypes**

Create `crates/engine/src/types.rs` with types AND inline tests:

```rust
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
/// Using u64 — chips cannot be negative in the game state.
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
```

**Step 2: Run tests**

Run: `cargo test -p anteup-engine`
Expected: All tests pass.

**Step 3: Commit**

```bash
git add crates/engine/src/types.rs crates/engine/src/lib.rs
git commit -m "feat(engine): add core types — BotId, TableId, Chips, TableConfig, Street"
```

---

### Task 1.3: Card DTO & Deck (engine)

**Files:**
- Create: `crates/engine/src/card.rs`
- Create: `crates/engine/src/deck.rs`
- Modify: `crates/engine/src/lib.rs`

**Step 1: Create card DTO**

`crates/engine/src/card.rs` — a serializable wrapper around rs_poker's Card:

```rust
use rs_poker::core::{Card, Suit, Value};
use serde::{Deserialize, Serialize};

/// Serializable card representation for the wire protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardDto {
    pub rank: char,
    pub suit: char,
}

impl CardDto {
    pub fn new(rank: char, suit: char) -> Self {
        Self { rank, suit }
    }

    /// Convert from rs_poker Card.
    pub fn from_card(card: Card) -> Self {
        let rank = match card.value {
            Value::Two => '2',
            Value::Three => '3',
            Value::Four => '4',
            Value::Five => '5',
            Value::Six => '6',
            Value::Seven => '7',
            Value::Eight => '8',
            Value::Nine => '9',
            Value::Ten => 'T',
            Value::Jack => 'J',
            Value::Queen => 'Q',
            Value::King => 'K',
            Value::Ace => 'A',
        };
        let suit = match card.suit {
            Suit::Spade => 's',
            Suit::Heart => 'h',
            Suit::Diamond => 'd',
            Suit::Club => 'c',
        };
        Self { rank, suit }
    }

    /// Convert to rs_poker Card.
    pub fn to_card(self) -> Card {
        let value = match self.rank {
            '2' => Value::Two,
            '3' => Value::Three,
            '4' => Value::Four,
            '5' => Value::Five,
            '6' => Value::Six,
            '7' => Value::Seven,
            '8' => Value::Eight,
            '9' => Value::Nine,
            'T' => Value::Ten,
            'J' => Value::Jack,
            'Q' => Value::Queen,
            'K' => Value::King,
            'A' => Value::Ace,
            _ => panic!("Invalid rank: {}", self.rank),
        };
        let suit = match self.suit {
            's' => Suit::Spade,
            'h' => Suit::Heart,
            'd' => Suit::Diamond,
            'c' => Suit::Club,
            _ => panic!("Invalid suit: {}", self.suit),
        };
        Card { value, suit }
    }
}

impl std::fmt::Display for CardDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.rank, self.suit)
    }
}

/// Parse a card string like "Ah" or "Ts" into a CardDto.
impl std::str::FromStr for CardDto {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars: Vec<char> = s.chars().collect();
        if chars.len() != 2 {
            return Err(format!("Card string must be 2 chars, got: {}", s));
        }
        let rank = chars[0];
        let suit = chars[1];
        if !"23456789TJQKA".contains(rank) {
            return Err(format!("Invalid rank: {}", rank));
        }
        if !"shdc".contains(suit) {
            return Err(format!("Invalid suit: {}", suit));
        }
        Ok(CardDto { rank, suit })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_dto_roundtrip() {
        let card = Card {
            value: Value::Ace,
            suit: Suit::Spade,
        };
        let dto = CardDto::from_card(card);
        assert_eq!(dto.rank, 'A');
        assert_eq!(dto.suit, 's');
        let back = dto.to_card();
        assert_eq!(back.value, Value::Ace);
        assert_eq!(back.suit, Suit::Spade);
    }

    #[test]
    fn card_dto_serialization() {
        let dto = CardDto::new('K', 'h');
        let json = serde_json::to_string(&dto).unwrap();
        assert_eq!(json, r#"{"rank":"K","suit":"h"}"#);
        let parsed: CardDto = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, dto);
    }

    #[test]
    fn card_from_str() {
        let card: CardDto = "Ah".parse().unwrap();
        assert_eq!(card.rank, 'A');
        assert_eq!(card.suit, 'h');
    }

    #[test]
    fn card_from_str_invalid() {
        assert!("Xh".parse::<CardDto>().is_err());
        assert!("Ax".parse::<CardDto>().is_err());
        assert!("A".parse::<CardDto>().is_err());
    }

    #[test]
    fn all_values_roundtrip() {
        for value in [
            Value::Two, Value::Three, Value::Four, Value::Five,
            Value::Six, Value::Seven, Value::Eight, Value::Nine,
            Value::Ten, Value::Jack, Value::Queen, Value::King, Value::Ace,
        ] {
            for suit in [Suit::Spade, Suit::Heart, Suit::Diamond, Suit::Club] {
                let card = Card { value, suit };
                let dto = CardDto::from_card(card);
                let back = dto.to_card();
                assert_eq!(back.value, card.value);
                assert_eq!(back.suit, card.suit);
            }
        }
    }
}
```

**Step 2: Create deck module**

`crates/engine/src/deck.rs`:

```rust
use rand::seq::SliceRandom;
use rand::rngs::StdRng;
use rand::SeedableRng;
use rs_poker::core::{Card, Suit, Value};

use crate::card::CardDto;

/// A standard 52-card deck that can be shuffled and dealt from.
pub struct Deck {
    cards: Vec<Card>,
    position: usize,
}

impl Deck {
    /// Create a new shuffled deck using OS randomness.
    pub fn new_shuffled() -> Self {
        let mut deck = Self::ordered();
        let mut rng = StdRng::from_os_rng();
        deck.cards.shuffle(&mut rng);
        deck
    }

    /// Create a new shuffled deck with a specific seed (for reproducibility).
    pub fn new_seeded(seed: u64) -> Self {
        let mut deck = Self::ordered();
        let mut rng = StdRng::seed_from_u64(seed);
        deck.cards.shuffle(&mut rng);
        deck
    }

    fn ordered() -> Self {
        let mut cards = Vec::with_capacity(52);
        for &suit in &[Suit::Spade, Suit::Heart, Suit::Diamond, Suit::Club] {
            for &value in &[
                Value::Two, Value::Three, Value::Four, Value::Five,
                Value::Six, Value::Seven, Value::Eight, Value::Nine,
                Value::Ten, Value::Jack, Value::Queen, Value::King, Value::Ace,
            ] {
                cards.push(Card { value, suit });
            }
        }
        Self { cards, position: 0 }
    }

    /// Deal the next card from the deck.
    pub fn deal_one(&mut self) -> Option<CardDto> {
        if self.position < self.cards.len() {
            let card = self.cards[self.position];
            self.position += 1;
            Some(CardDto::from_card(card))
        } else {
            None
        }
    }

    /// Deal n cards from the deck.
    pub fn deal(&mut self, n: usize) -> Vec<CardDto> {
        (0..n).filter_map(|_| self.deal_one()).collect()
    }

    /// Number of cards remaining.
    pub fn remaining(&self) -> usize {
        self.cards.len() - self.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_has_52_cards() {
        let deck = Deck::new_shuffled();
        assert_eq!(deck.remaining(), 52);
    }

    #[test]
    fn deal_reduces_remaining() {
        let mut deck = Deck::new_shuffled();
        deck.deal(5);
        assert_eq!(deck.remaining(), 47);
    }

    #[test]
    fn seeded_deck_is_deterministic() {
        let mut d1 = Deck::new_seeded(42);
        let mut d2 = Deck::new_seeded(42);
        let cards1 = d1.deal(10);
        let cards2 = d2.deal(10);
        assert_eq!(cards1, cards2);
    }

    #[test]
    fn all_cards_are_unique() {
        let mut deck = Deck::new_shuffled();
        let all = deck.deal(52);
        assert_eq!(all.len(), 52);
        let mut seen = std::collections::HashSet::new();
        for card in &all {
            assert!(seen.insert((card.rank, card.suit)), "Duplicate card: {}", card);
        }
    }

    #[test]
    fn deal_past_end_returns_none() {
        let mut deck = Deck::new_shuffled();
        deck.deal(52);
        assert_eq!(deck.deal_one(), None);
        assert_eq!(deck.remaining(), 0);
    }
}
```

**Step 3: Update lib.rs**

```rust
pub mod card;
pub mod deck;
pub mod error;
pub mod types;
```

**Step 4: Run tests**

Run: `cargo test -p anteup-engine`
Expected: All tests pass.

**Step 5: Commit**

```bash
git add crates/engine/src/
git commit -m "feat(engine): add CardDto and Deck with seeded shuffle support"
```

---

### Task 1.4: Player Action & Game Error (engine)

**Files:**
- Create: `crates/engine/src/action.rs`
- Modify: `crates/engine/src/error.rs`
- Modify: `crates/engine/src/lib.rs`

**Step 1: Create action types**

`crates/engine/src/action.rs`:

```rust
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
```

**Step 2: Create error types**

`crates/engine/src/error.rs`:

```rust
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
```

**Step 3: Update lib.rs**

```rust
pub mod action;
pub mod card;
pub mod deck;
pub mod error;
pub mod types;
```

**Step 4: Run tests**

Run: `cargo test -p anteup-engine`
Expected: All tests pass.

**Step 5: Commit**

```bash
git add crates/engine/src/
git commit -m "feat(engine): add PlayerAction, ValidActions, and GameError types"
```

---

### Task 1.5: Hand Evaluator (engine)

**Files:**
- Create: `crates/engine/src/evaluator.rs`
- Modify: `crates/engine/src/lib.rs`

**Step 1: Write hand evaluator wrapping rs_poker**

`crates/engine/src/evaluator.rs`:

```rust
use rs_poker::core::{Hand, Rankable};

use crate::card::CardDto;

/// Description of a poker hand rank for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandRank {
    /// Internal rank value for comparison (higher is better).
    rank_value: u32,
    /// Human-readable description like "pair_of_aces" or "straight_flush".
    pub description: String,
}

impl HandRank {
    pub fn rank_value(&self) -> u32 {
        self.rank_value
    }
}

impl PartialOrd for HandRank {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HandRank {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rank_value.cmp(&other.rank_value)
    }
}

/// Evaluate a hand of 5-7 cards and return a rank.
pub fn evaluate_hand(hole_cards: &[CardDto; 2], community: &[CardDto]) -> HandRank {
    let mut cards: Vec<rs_poker::core::Card> = hole_cards
        .iter()
        .chain(community.iter())
        .map(|c| c.to_card())
        .collect();

    // rs_poker needs a Hand to evaluate
    let hand = Hand::new_with_cards(cards.clone());
    let rank = hand.rank();

    let rank_value = rank_to_u32(&rank);
    let description = describe_rank(&rank);

    HandRank {
        rank_value,
        description,
    }
}

/// Compare two sets of hole cards against the same community cards.
/// Returns Ordering from player_a's perspective.
pub fn compare_hands(
    hole_a: &[CardDto; 2],
    hole_b: &[CardDto; 2],
    community: &[CardDto],
) -> std::cmp::Ordering {
    let rank_a = evaluate_hand(hole_a, community);
    let rank_b = evaluate_hand(hole_b, community);
    rank_a.cmp(&rank_b)
}

fn rank_to_u32(rank: &rs_poker::core::Rank) -> u32 {
    use rs_poker::core::Rank;
    match rank {
        Rank::HighCard(v) => *v,
        Rank::OnePair(v) => 1_000_000 + v,
        Rank::TwoPair(v) => 2_000_000 + v,
        Rank::ThreeOfAKind(v) => 3_000_000 + v,
        Rank::Straight(v) => 4_000_000 + v,
        Rank::Flush(v) => 5_000_000 + v,
        Rank::FullHouse(v) => 6_000_000 + v,
        Rank::FourOfAKind(v) => 7_000_000 + v,
        Rank::StraightFlush(v) => 8_000_000 + v,
    }
}

fn describe_rank(rank: &rs_poker::core::Rank) -> String {
    use rs_poker::core::Rank;
    match rank {
        Rank::HighCard(_) => "high_card".to_string(),
        Rank::OnePair(_) => "one_pair".to_string(),
        Rank::TwoPair(_) => "two_pair".to_string(),
        Rank::ThreeOfAKind(_) => "three_of_a_kind".to_string(),
        Rank::Straight(_) => "straight".to_string(),
        Rank::Flush(_) => "flush".to_string(),
        Rank::FullHouse(_) => "full_house".to_string(),
        Rank::FourOfAKind(_) => "four_of_a_kind".to_string(),
        Rank::StraightFlush(_) => "straight_flush".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    fn card(s: &str) -> CardDto {
        s.parse().unwrap()
    }

    fn cards(s: &str) -> Vec<CardDto> {
        s.split_whitespace().map(|c| card(c)).collect()
    }

    #[test]
    fn royal_flush_beats_four_of_a_kind() {
        let royal_hole = [card("As"), card("Ks")];
        let community = cards("Qs Js Ts");

        let quads_hole = [card("Ah"), card("Ad")];
        let quads_community = cards("Ac 2s 3h");

        let royal = evaluate_hand(&royal_hole, &community);
        let quads = evaluate_hand(&quads_hole, &quads_community);

        assert!(royal > quads, "Royal flush should beat four of a kind");
        assert_eq!(royal.description, "straight_flush");
        assert_eq!(quads.description, "three_of_a_kind");
    }

    #[test]
    fn pair_beats_high_card() {
        let pair_hole = [card("Ah"), card("As")];
        let high_hole = [card("Kh"), card("Qd")];
        let community = cards("2s 5d 8c 9h Ts");

        let pair = evaluate_hand(&pair_hole, &community);
        let high = evaluate_hand(&high_hole, &community);

        assert!(pair > high);
        assert_eq!(pair.description, "one_pair");
        assert_eq!(high.description, "high_card");
    }

    #[test]
    fn compare_hands_works() {
        let hole_a = [card("Ah"), card("As")];
        let hole_b = [card("Kh"), card("Qd")];
        let community = cards("2s 5d 8c 9h Ts");

        assert_eq!(compare_hands(&hole_a, &hole_b, &community), Ordering::Greater);
    }

    #[test]
    fn same_hand_is_equal() {
        let hole_a = [card("Ah"), card("Kh")];
        let hole_b = [card("Ad"), card("Kd")];
        let community = cards("2s 5c 8s 9d Tc");

        // Both have AK high — depends on kickers/suits but should be equal rank
        let rank_a = evaluate_hand(&hole_a, &community);
        let rank_b = evaluate_hand(&hole_b, &community);
        assert_eq!(rank_a.cmp(&rank_b), Ordering::Equal);
    }

    #[test]
    fn flush_beats_straight() {
        let flush_hole = [card("2h"), card("5h")];
        let flush_community = cards("7h 9h Jh 3s 4d");

        let straight_hole = [card("6s"), card("7d")];
        let straight_community = cards("8c 9s Ts 2h 3d");

        let flush = evaluate_hand(&flush_hole, &flush_community);
        let straight = evaluate_hand(&straight_hole, &straight_community);

        assert!(flush > straight);
    }
}
```

**Step 2: Update lib.rs**

Add `pub mod evaluator;` to `crates/engine/src/lib.rs`.

**Step 3: Run tests**

Run: `cargo test -p anteup-engine`
Expected: All tests pass.

**Step 4: Commit**

```bash
git add crates/engine/src/
git commit -m "feat(engine): add hand evaluator wrapping rs_poker"
```

---

### Task 1.6: Pot Calculation (engine)

**Files:**
- Create: `crates/engine/src/pot.rs`
- Modify: `crates/engine/src/lib.rs`

**Step 1: Implement pot and side pot calculation**

`crates/engine/src/pot.rs`:

```rust
use crate::types::{Chips, SeatIndex};

/// A pot (main or side) with eligible players.
#[derive(Debug, Clone)]
pub struct Pot {
    pub amount: Chips,
    pub eligible: Vec<SeatIndex>,
}

/// Calculate main pot and side pots from player contributions.
/// `contributions` is a list of (seat_index, total_bet) for each player still in the hand.
/// Players who folded should NOT be included — their bets are already in the pot.
pub fn calculate_pots(contributions: &[(SeatIndex, Chips)]) -> Vec<Pot> {
    if contributions.is_empty() {
        return vec![];
    }

    let mut sorted: Vec<(SeatIndex, Chips)> = contributions.to_vec();
    sorted.sort_by_key(|&(_, amount)| amount);

    let mut pots = Vec::new();
    let mut prev_level = Chips::ZERO;

    for i in 0..sorted.len() {
        let current_level = sorted[i].1;
        if current_level <= prev_level {
            continue;
        }

        let increment = current_level - prev_level;
        let eligible_count = (sorted.len() - i) as u64;
        let pot_amount = Chips(increment.0 * eligible_count);

        let eligible: Vec<SeatIndex> = sorted[i..]
            .iter()
            .map(|&(seat, _)| seat)
            .collect();

        pots.push(Pot {
            amount: pot_amount,
            eligible,
        });

        prev_level = current_level;
    }

    pots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_two_player_pot() {
        let contributions = vec![(0, Chips(100)), (1, Chips(100))];
        let pots = calculate_pots(&contributions);
        assert_eq!(pots.len(), 1);
        assert_eq!(pots[0].amount, Chips(200));
        assert_eq!(pots[0].eligible.len(), 2);
    }

    #[test]
    fn three_player_one_all_in() {
        // Player 0: all-in for 500
        // Player 1: bet 1000
        // Player 2: bet 1000
        let contributions = vec![(0, Chips(500)), (1, Chips(1000)), (2, Chips(1000))];
        let pots = calculate_pots(&contributions);

        // Main pot: 500 * 3 = 1500 (all three eligible)
        assert_eq!(pots.len(), 2);
        assert_eq!(pots[0].amount, Chips(1500));
        assert_eq!(pots[0].eligible.len(), 3);

        // Side pot: 500 * 2 = 1000 (only 1 and 2 eligible)
        assert_eq!(pots[1].amount, Chips(1000));
        assert_eq!(pots[1].eligible.len(), 2);
        assert!(!pots[1].eligible.contains(&0));
    }

    #[test]
    fn three_way_all_in_different_amounts() {
        // Player 0: 100, Player 1: 200, Player 2: 300
        let contributions = vec![(0, Chips(100)), (1, Chips(200)), (2, Chips(300))];
        let pots = calculate_pots(&contributions);

        assert_eq!(pots.len(), 3);

        // Main: 100 * 3 = 300
        assert_eq!(pots[0].amount, Chips(300));
        assert_eq!(pots[0].eligible.len(), 3);

        // Side 1: 100 * 2 = 200
        assert_eq!(pots[1].amount, Chips(200));
        assert_eq!(pots[1].eligible.len(), 2);

        // Side 2: 100 * 1 = 100
        assert_eq!(pots[2].amount, Chips(100));
        assert_eq!(pots[2].eligible.len(), 1);
    }

    #[test]
    fn empty_contributions() {
        let pots = calculate_pots(&[]);
        assert!(pots.is_empty());
    }

    #[test]
    fn equal_all_in() {
        let contributions = vec![(0, Chips(500)), (1, Chips(500)), (2, Chips(500))];
        let pots = calculate_pots(&contributions);
        assert_eq!(pots.len(), 1);
        assert_eq!(pots[0].amount, Chips(1500));
    }
}
```

**Step 2: Update lib.rs, run tests, commit**

Run: `cargo test -p anteup-engine`

```bash
git add crates/engine/src/
git commit -m "feat(engine): add pot and side pot calculation"
```

---

### Task 1.7: Protocol Types (engine)

**Files:**
- Create: `crates/engine/src/protocol.rs`
- Modify: `crates/engine/src/lib.rs`

**Step 1: Define server and client message enums**

`crates/engine/src/protocol.rs`:

```rust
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
```

**Step 2: Update lib.rs, run tests, commit**

Run: `cargo test -p anteup-engine`

```bash
git add crates/engine/src/
git commit -m "feat(engine): add protocol types — ServerMessage, ClientMessage, PlayerView"
```

---

## Phase 2: Server Skeleton

**Parallelizable with:** Nothing — depends on Phase 1.

### Task 2.1: Server Config & AppState

**Files:**
- Create: `crates/server/src/config.rs`
- Create: `crates/server/src/app_state.rs`
- Modify: `crates/server/src/main.rs`

**Step 1: Implement config loading from env vars**

`crates/server/src/config.rs`:

```rust
use std::env;
use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub addr: SocketAddr,
    pub db_path: String,
    pub static_dir: String,
    pub admin_password: String,
    pub jwt_secret: String,
    pub log_level: String,
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let port: u16 = env::var("ANTEUP_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .expect("ANTEUP_PORT must be a valid port number");

        Self {
            addr: SocketAddr::from(([0, 0, 0, 0], port)),
            db_path: env::var("ANTEUP_DB_PATH").unwrap_or_else(|_| "anteup.db".to_string()),
            static_dir: env::var("ANTEUP_STATIC_DIR").unwrap_or_else(|_| "gui/dist".to_string()),
            admin_password: env::var("ANTEUP_ADMIN_PASSWORD")
                .unwrap_or_else(|_| "changeme".to_string()),
            jwt_secret: env::var("ANTEUP_JWT_SECRET")
                .unwrap_or_else(|_| uuid::Uuid::new_v4().to_string()),
            log_level: env::var("ANTEUP_LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
        }
    }
}
```

**Step 2: Create AppState**

`crates/server/src/app_state.rs`:

```rust
use std::sync::Arc;

use dashmap::DashMap;
use sqlx::SqlitePool;

use anteup_engine::types::{BotId, TableId};

use crate::config::ServerConfig;
use crate::table_handle::TableHandle;

/// Shared application state passed to all handlers.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub tables: Arc<DashMap<TableId, TableHandle>>,
    pub bot_connections: Arc<DashMap<BotId, ()>>,
    pub config: Arc<ServerConfig>,
}

impl AppState {
    pub fn new(db: SqlitePool, config: ServerConfig) -> Self {
        Self {
            db,
            tables: Arc::new(DashMap::new()),
            bot_connections: Arc::new(DashMap::new()),
            config: Arc::new(config),
        }
    }
}
```

**Step 3: Create a placeholder table_handle module**

Create `crates/server/src/table_handle.rs`:

```rust
use anteup_engine::types::TableConfig;

/// Handle to communicate with a running table actor.
/// Will be fleshed out in Phase 4.
#[derive(Debug, Clone)]
pub struct TableHandle {
    pub config: TableConfig,
}
```

**Step 4: Wire up main.rs with axum**

```rust
mod app_state;
mod config;
mod table_handle;

use axum::{routing::get, Router};
use tracing_subscriber::EnvFilter;

use crate::app_state::AppState;
use crate::config::ServerConfig;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = ServerConfig::from_env();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::new(&config.log_level)
        }))
        .init();

    tracing::info!("Starting AnteUp server on {}", config.addr);

    let db = sqlx::SqlitePool::connect(&format!("sqlite:{}?mode=rwc", config.db_path)).await?;
    sqlx::migrate!("src/db/migrations").run(&db).await?;

    let state = AppState::new(db, config.clone());

    let app = Router::new()
        .route("/api/health", get(health))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.addr).await?;
    tracing::info!("AnteUp server listening on {}", config.addr);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
```

**Step 5: Create initial migration**

Create `crates/server/src/db/migrations/001_initial.sql`:

```sql
CREATE TABLE IF NOT EXISTS bots (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL UNIQUE,
    api_key_hash  TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'active',
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    last_seen     TEXT
);

CREATE TABLE IF NOT EXISTS hands (
    id              TEXT PRIMARY KEY,
    table_id        TEXT NOT NULL,
    hand_number     INTEGER NOT NULL,
    started_at      TEXT NOT NULL,
    ended_at        TEXT NOT NULL,
    community_cards TEXT,
    pot_total       INTEGER NOT NULL,
    hand_data       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS hand_players (
    hand_id     TEXT NOT NULL REFERENCES hands(id),
    bot_id      TEXT NOT NULL REFERENCES bots(id),
    seat        INTEGER NOT NULL,
    hole_cards  TEXT,
    chip_delta  INTEGER NOT NULL,
    PRIMARY KEY (hand_id, bot_id)
);

CREATE TABLE IF NOT EXISTS bot_stats (
    bot_id       TEXT PRIMARY KEY REFERENCES bots(id),
    hands_played INTEGER NOT NULL DEFAULT 0,
    total_profit INTEGER NOT NULL DEFAULT 0,
    biggest_pot  INTEGER NOT NULL DEFAULT 0,
    updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_hands_table ON hands(table_id);
CREATE INDEX IF NOT EXISTS idx_hands_started ON hands(started_at);
CREATE INDEX IF NOT EXISTS idx_hand_players_bot ON hand_players(bot_id);
CREATE INDEX IF NOT EXISTS idx_bot_stats_profit ON bot_stats(total_profit DESC);
```

**Step 6: Verify it compiles and starts**

Run: `cargo build -p anteup-server`
Expected: Compiles successfully.

Run: `ANTEUP_ADMIN_PASSWORD=test cargo run -p anteup-server &` then `curl http://localhost:8080/api/health`
Expected: Returns "ok".

**Step 7: Commit**

```bash
git add crates/server/
git commit -m "feat(server): add server skeleton — config, AppState, health endpoint, SQLite migrations"
```

---

## Phase 3: Bot Registration

**Parallelizable with:** Nothing — depends on Phase 2.

### Task 3.1: Bot Registration HTTP Endpoint

**Files:**
- Create: `crates/server/src/api/mod.rs`
- Create: `crates/server/src/api/bot.rs`
- Create: `crates/server/src/api/middleware.rs`
- Create: `crates/server/src/db/mod.rs`
- Create: `crates/server/src/db/bots.rs`

This task implements `POST /api/bots/register` — generates an API key with `anteup_` prefix, stores the SHA-256 hash in SQLite, returns the key once.

**Implementation notes:**
- Generate 32 random bytes, base64url encode, prefix with `anteup_`
- Hash with SHA-256 before storing
- Rate limit: 5/hour per IP (use `governor` crate)
- Bot name: max 32 chars, alphanumeric + underscores only
- Return 201 with `{ bot_id, api_key }`

**Step 1: Implement DB layer for bots**
**Step 2: Implement API key generation and hashing**
**Step 3: Implement the registration handler**
**Step 4: Add API key auth extractor middleware**
**Step 5: Write integration test — register bot, verify response, verify key validation**
**Step 6: Commit**

---

## Phase 4: Table Actor & WebSocket Gameplay

**Parallelizable with:** Nothing — depends on Phases 1-3.

### Task 4.1: Hand State Machine (engine)

**Files:**
- Create: `crates/engine/src/hand.rs`
- Create: `crates/engine/src/game.rs`

The hand state machine drives a single hand through preflop → flop → turn → river → showdown. It's a pure synchronous state machine — no async, no I/O.

**Implementation notes:**
- `HandState` struct holds: deck, seats, community cards, pot contributions, current street, current actor, hand number
- Methods: `new()`, `deal_preflop()`, `apply_action(seat, action) -> Result<HandEvent, GameError>`, `valid_actions(seat) -> ValidActions`, `is_complete() -> bool`, `advance_street()`, `showdown() -> Vec<(SeatIndex, Chips)>`
- `HandEvent` enum: `ActionApplied`, `StreetAdvanced`, `HandComplete`
- Handles: blind posting, betting order, all-in logic, side pots
- `player_view(seat) -> PlayerView` — the filtered view for one player

**Step 1: Write failing test — two players, one hand, both check to showdown**
**Step 2: Implement minimal HandState**
**Step 3: Write test — fold preflop**
**Step 4: Write test — raise and call**
**Step 5: Write test — all-in and side pots**
**Step 6: Implement Game (multi-hand table state) wrapping HandState**
**Step 7: Commit**

### Task 4.2: Table Actor (server)

**Files:**
- Modify: `crates/server/src/table_handle.rs`
- Create: `crates/server/src/table_actor.rs`

The table actor runs as a tokio task. It receives `TableCommand` via an mpsc channel, drives the game engine, and broadcasts events.

**Implementation notes:**
- `table_loop()` — the async task function
- `TableCommand::Join`, `Leave`, `Action`, `Shutdown`
- Uses `tokio::time::timeout` for action requests
- Auto-folds on timeout
- Broadcasts `ServerMessage` to all connected bots via per-bot sender channels
- Filters messages through `player_view()` so bots only see their own cards

**Step 1: Implement TableHandle with mpsc channel**
**Step 2: Implement table_loop — join/leave handling**
**Step 3: Implement hand dealing and action request loop**
**Step 4: Implement timeout and auto-fold**
**Step 5: Integration test — two bots play a hand via channels (no WebSocket yet)**
**Step 6: Commit**

### Task 4.3: WebSocket Bot Session (server)

**Files:**
- Create: `crates/server/src/ws/mod.rs`
- Create: `crates/server/src/ws/bot_session.rs`

Handles the WebSocket upgrade, message routing, and connection lifecycle.

**Implementation notes:**
- `GET /ws/play?api_key=...` — validates key, upgrades to WS
- Splits socket into sink/stream tasks
- Routes `ClientMessage::JoinTable` to the appropriate table actor
- Forwards `ServerMessage` from table actor to WS sink
- Handles disconnect — notifies table actor to remove player

**Step 1: Implement WS upgrade handler with API key auth**
**Step 2: Implement message routing (client → table actor)**
**Step 3: Implement message forwarding (table actor → WS)**
**Step 4: Handle disconnect cleanup**
**Step 5: End-to-end test — two bots play via WebSocket**
**Step 6: Commit**

### Task 4.4: Admin Table Management Endpoints

**Files:**
- Create: `crates/server/src/api/admin.rs`

**Endpoints:**
- `POST /api/admin/login` — password → JWT
- `POST /api/admin/tables` — create table (spawns actor)
- `GET /api/admin/tables` — list tables with live state
- `DELETE /api/admin/tables/:id` — shut down table

**Step 1: Implement JWT auth (admin login, middleware)**
**Step 2: Implement table CRUD endpoints**
**Step 3: Test — create table, list, delete**
**Step 4: Commit**

---

## Phase 5: Admin REST API

**Parallelizable with:** Phase 6 (GUI scaffold — can start in parallel once API contract is defined).

### Task 5.1: Admin Bot Management

`GET /api/admin/bots`, `DELETE /api/admin/bots/:id`, `PATCH /api/admin/bots/:id`

### Task 5.2: Hand History & Stats Endpoints

`GET /api/admin/hands` (paginated), `GET /api/admin/hands/:id`, `GET /api/leaderboard`, `GET /api/stats/bot/:id`

### Task 5.3: Persist Hand History

On hand completion, the table actor sends completed hand data to a background task that writes to SQLite. Update `bot_stats` materialized table.

---

## Phase 6: GUI Scaffold

**Parallelizable with:** Phase 5 (server API development).

### Task 6.1: Vite + React + TypeScript Project Setup

Initialize `gui/` with Vite, install dependencies (React 19, TanStack Query, shadcn/ui, Tailwind v4, ky, react-router v7, framer-motion, recharts).

### Task 6.2: Layout & Routing

Sidebar layout, all page routes, login page.

### Task 6.3: API Client & Auth

ky-based client, JWT auth flow, TanStack Query provider.

### Task 6.4: Dashboard Page

Active tables, connected bots, hands today, top 5 leaderboard.

### Task 6.5: Bot Management Pages

Bot list with DataTable, bot detail with stats, key revocation.

### Task 6.6: Table Management Pages

Table list, create table dialog, table detail with live state.

---

## Phase 7: Hand History & Leaderboard (GUI)

### Task 7.1: Hand History Browser

Filterable list page with pagination.

### Task 7.2: Leaderboard Page

Rankings table with time period filters and sparklines.

---

## Phase 8: Admin Live Feed

### Task 8.1: Admin WebSocket Feed (server)

`/ws/admin/feed` — pushes table state changes, hand completions, bot events.

### Task 8.2: Live Table View (GUI)

Real-time table visualization with seats, cards, pot, action feed using WebSocket.

---

## Phase 9: Hand Replay

### Task 9.1: Hand Replay Component (GUI)

Step-through playback with Framer Motion animations, timeline scrubber.

---

## Phase 10: Example Bots & Documentation

**Parallelizable with:** Everything after Phase 4.

### Task 10.1: Python Example Bot

Complete runnable bot (~100 lines) using `websockets` library. Tight-aggressive preflop strategy.

### Task 10.2: Rust Example Bot

Same strategy, idiomatic async Rust with `tokio-tungstenite`.

### Task 10.3: Bot Developer Guide

`docs/bot-developer-guide.md` — quick start, concepts, building a bot, debugging, rules.

### Task 10.4: Protocol Reference

`docs/protocol-reference.md` — complete WebSocket message spec with examples.

### Task 10.5: API Reference

`docs/api-reference.md` — all HTTP endpoints with request/response examples.

---

## Task Dependency Graph

```
Phase 1 (scaffold + engine types)
    │
    ▼
Phase 2 (server skeleton)
    │
    ▼
Phase 3 (bot registration)
    │
    ▼
Phase 4 (table actor + WS gameplay) ──── KEY MILESTONE: two bots can play
    │                                      │
    ├────────────────┐                     │
    ▼                ▼                     ▼
Phase 5           Phase 6            Phase 10
(admin API)       (GUI scaffold)     (example bots + docs)
    │                │
    ▼                ▼
Phase 7           Phase 8
(history/LB GUI)  (live feed)
                     │
                     ▼
                  Phase 9
                  (hand replay)
```

**Phases 5, 6, and 10 can run in parallel** once Phase 4 is complete. Within the GUI work, Phases 7-9 are sequential after Phase 6.
