use crate::hand::{HandEvent, HandState};
use crate::types::*;

/// A seated player at the table (persists between hands).
#[derive(Debug, Clone)]
pub struct TablePlayer {
    pub bot_id: BotId,
    pub name: String,
    pub stack: Chips,
    pub seat: SeatIndex,
    pub sitting_out: bool,
    pub consecutive_timeouts: u32,
}

/// Table-level game state that manages multiple hands.
pub struct Game {
    pub table_id: TableId,
    pub config: TableConfig,
    pub players: Vec<TablePlayer>,
    pub current_hand: Option<HandState>,
    pub hand_count: u64,
    pub dealer_idx: usize,
}

impl Game {
    pub fn new(table_id: TableId, config: TableConfig) -> Self {
        Self {
            table_id,
            config,
            players: Vec::new(),
            current_hand: None,
            hand_count: 0,
            dealer_idx: 0,
        }
    }

    /// Seat a player at the table. Returns the seat index.
    pub fn seat_player(
        &mut self,
        bot_id: BotId,
        name: String,
        buy_in: Chips,
    ) -> Result<SeatIndex, crate::error::GameError> {
        // Check if already seated
        if self.players.iter().any(|p| p.bot_id == bot_id) {
            return Err(crate::error::GameError::AlreadySeated);
        }

        // Check table capacity
        if self.players.len() >= self.config.max_players as usize {
            return Err(crate::error::GameError::TableFull);
        }

        // Validate buy-in
        if buy_in < self.config.min_buy_in || buy_in > self.config.max_buy_in {
            return Err(crate::error::GameError::InvalidBuyIn {
                min: self.config.min_buy_in,
                max: self.config.max_buy_in,
            });
        }

        // Find first available seat
        let occupied: std::collections::HashSet<SeatIndex> =
            self.players.iter().map(|p| p.seat).collect();
        let seat = (0..self.config.max_players)
            .find(|s| !occupied.contains(s))
            .unwrap();

        self.players.push(TablePlayer {
            bot_id,
            name,
            stack: buy_in,
            seat,
            sitting_out: false,
            consecutive_timeouts: 0,
        });

        Ok(seat)
    }

    /// Remove a player from the table. Returns their remaining stack.
    pub fn remove_player(&mut self, bot_id: BotId) -> Result<Chips, crate::error::GameError> {
        let idx = self.players.iter().position(|p| p.bot_id == bot_id)
            .ok_or(crate::error::GameError::NotSeated)?;
        let player = self.players.remove(idx);
        // Adjust dealer index if needed
        if self.players.is_empty() {
            self.dealer_idx = 0;
        } else if self.dealer_idx >= self.players.len() {
            self.dealer_idx = 0;
        }
        Ok(player.stack)
    }

    /// Check if we have enough players to start a hand.
    pub fn can_start_hand(&self) -> bool {
        let active = self.players.iter().filter(|p| !p.sitting_out && p.stack > Chips::ZERO).count();
        active >= 2 && self.current_hand.is_none()
    }

    /// Start a new hand. Returns the initial events.
    pub fn start_hand(&mut self, seed: Option<u64>) -> Option<Vec<HandEvent>> {
        if !self.can_start_hand() {
            return None;
        }

        self.hand_count += 1;

        // Build player list (only those with chips and not sitting out)
        let active_players: Vec<(BotId, String, Chips, SeatIndex)> = self.players.iter()
            .filter(|p| !p.sitting_out && p.stack > Chips::ZERO)
            .map(|p| (p.bot_id, p.name.clone(), p.stack, p.seat))
            .collect();

        // Advance dealer to next active player
        if self.hand_count > 1 {
            self.advance_dealer();
        }

        let mut hand = HandState::new(
            self.hand_count,
            self.config.clone(),
            active_players,
            self.dealer_idx,
            seed,
        );

        let events = hand.deal_preflop();
        self.current_hand = Some(hand);
        Some(events)
    }

    /// Apply an action to the current hand.
    pub fn apply_action(
        &mut self,
        bot_id: BotId,
        action: crate::action::PlayerAction,
    ) -> Result<Vec<HandEvent>, crate::error::GameError> {
        let hand = self.current_hand.as_mut()
            .ok_or(crate::error::GameError::InvalidAction {
                reason: "No hand in progress".to_string(),
            })?;

        // Find the seat for this bot
        let seat = hand.seats.iter()
            .find(|s| s.bot_id == bot_id)
            .map(|s| s.seat)
            .ok_or(crate::error::GameError::NotSeated)?;

        let events = hand.apply_action(seat, action)?;

        // If hand is complete, update table player stacks
        if hand.is_complete() {
            for hand_seat in &hand.seats {
                if let Some(player) = self.players.iter_mut().find(|p| p.bot_id == hand_seat.bot_id) {
                    player.stack = hand_seat.stack;
                }
            }
        }

        Ok(events)
    }

    /// Record a timeout for a player.
    pub fn record_timeout(&mut self, bot_id: BotId) {
        if let Some(player) = self.players.iter_mut().find(|p| p.bot_id == bot_id) {
            player.consecutive_timeouts += 1;
            if player.consecutive_timeouts >= 3 {
                player.sitting_out = true;
            }
        }
    }

    /// Reset timeout counter when a player acts normally.
    pub fn reset_timeout(&mut self, bot_id: BotId) {
        if let Some(player) = self.players.iter_mut().find(|p| p.bot_id == bot_id) {
            player.consecutive_timeouts = 0;
        }
    }

    /// Finish the current hand (clear it so a new one can start).
    pub fn finish_hand(&mut self) {
        self.current_hand = None;
    }

    fn advance_dealer(&mut self) {
        if self.players.is_empty() {
            return;
        }
        let active_count = self.players.iter()
            .filter(|p| !p.sitting_out && p.stack > Chips::ZERO)
            .count();
        if active_count == 0 {
            return;
        }

        // Move dealer to next active player
        let n = self.players.len();
        for i in 1..=n {
            let idx = (self.dealer_idx + i) % n;
            if !self.players[idx].sitting_out && self.players[idx].stack > Chips::ZERO {
                self.dealer_idx = idx;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::PlayerAction;

    fn make_game() -> Game {
        Game::new(TableId::new(), TableConfig::default())
    }

    #[test]
    fn seat_and_remove_player() {
        let mut game = make_game();
        let bot = BotId::new();
        let seat = game.seat_player(bot, "TestBot".to_string(), Chips(10000)).unwrap();
        assert_eq!(seat, 0);
        assert_eq!(game.players.len(), 1);

        let stack = game.remove_player(bot).unwrap();
        assert_eq!(stack, Chips(10000));
        assert_eq!(game.players.len(), 0);
    }

    #[test]
    fn cannot_seat_duplicate() {
        let mut game = make_game();
        let bot = BotId::new();
        game.seat_player(bot, "TestBot".to_string(), Chips(10000)).unwrap();
        let result = game.seat_player(bot, "TestBot2".to_string(), Chips(10000));
        assert!(result.is_err());
    }

    #[test]
    fn cannot_seat_when_full() {
        let mut game = Game::new(TableId::new(), TableConfig {
            max_players: 2,
            ..TableConfig::default()
        });
        game.seat_player(BotId::new(), "Bot1".to_string(), Chips(10000)).unwrap();
        game.seat_player(BotId::new(), "Bot2".to_string(), Chips(10000)).unwrap();
        let result = game.seat_player(BotId::new(), "Bot3".to_string(), Chips(10000));
        assert!(result.is_err());
    }

    #[test]
    fn invalid_buy_in() {
        let mut game = make_game();
        let result = game.seat_player(BotId::new(), "Bot".to_string(), Chips(1));
        assert!(result.is_err());
    }

    #[test]
    fn need_two_players_to_start() {
        let mut game = make_game();
        game.seat_player(BotId::new(), "Bot1".to_string(), Chips(10000)).unwrap();
        assert!(!game.can_start_hand());

        game.seat_player(BotId::new(), "Bot2".to_string(), Chips(10000)).unwrap();
        assert!(game.can_start_hand());
    }

    #[test]
    fn play_full_hand_via_game() {
        let mut game = make_game();
        let bot1 = BotId::new();
        let bot2 = BotId::new();
        game.seat_player(bot1, "Bot1".to_string(), Chips(10000)).unwrap();
        game.seat_player(bot2, "Bot2".to_string(), Chips(10000)).unwrap();

        let events = game.start_hand(Some(42)).unwrap();
        assert!(!events.is_empty());

        // SB (bot1) folds
        let events = game.apply_action(bot1, PlayerAction::Fold).unwrap();
        assert!(events.iter().any(|e| matches!(e, HandEvent::HandComplete { .. })));

        // Clean up hand
        game.finish_hand();

        // Stacks should be updated
        let s1 = game.players.iter().find(|p| p.bot_id == bot1).unwrap().stack;
        let s2 = game.players.iter().find(|p| p.bot_id == bot2).unwrap().stack;
        assert_eq!(s1.0 + s2.0, 20000); // Chips conserved
    }

    #[test]
    fn timeout_tracking() {
        let mut game = make_game();
        let bot = BotId::new();
        game.seat_player(bot, "Bot1".to_string(), Chips(10000)).unwrap();

        game.record_timeout(bot);
        assert_eq!(game.players[0].consecutive_timeouts, 1);
        assert!(!game.players[0].sitting_out);

        game.record_timeout(bot);
        game.record_timeout(bot);
        assert!(game.players[0].sitting_out);

        game.reset_timeout(bot);
        assert_eq!(game.players[0].consecutive_timeouts, 0);
    }
}
