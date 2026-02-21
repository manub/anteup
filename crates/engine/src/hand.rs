use crate::action::{PlayerAction, ValidActions};
use crate::card::CardDto;
use crate::deck::Deck;
use crate::error::GameError;
use crate::evaluator;
use crate::pot::calculate_pots;
use crate::types::*;

/// State of a single player seat during a hand.
#[derive(Debug, Clone)]
pub struct SeatState {
    pub seat: SeatIndex,
    pub bot_id: BotId,
    pub name: String,
    pub stack: Chips,
    pub hole_cards: Option<[CardDto; 2]>,
    /// Total amount this player has bet in the current hand (across all streets).
    pub total_bet: Chips,
    /// Amount bet in the current street.
    pub street_bet: Chips,
    pub folded: bool,
    pub all_in: bool,
    /// Whether this player has taken a voluntary action on this street.
    acted_this_street: bool,
}

/// Events produced by the hand state machine.
#[derive(Debug, Clone)]
pub enum HandEvent {
    BlindsPosted {
        small_blind_seat: SeatIndex,
        big_blind_seat: SeatIndex,
    },
    CardsDealt,
    ActionApplied {
        seat: SeatIndex,
        action: PlayerAction,
        amount: Chips,
        pot: Chips,
    },
    StreetAdvanced {
        street: Street,
        cards: Vec<CardDto>,
    },
    HandComplete {
        winners: Vec<Winner>,
    },
}

#[derive(Debug, Clone)]
pub struct Winner {
    pub seat: SeatIndex,
    pub amount_won: Chips,
    pub hand_description: String,
    pub hole_cards: [CardDto; 2],
}

/// The hand state machine. Drives a single hand of poker.
/// Pure synchronous logic -- no I/O, no async.
pub struct HandState {
    pub hand_id: HandId,
    pub hand_number: u64,
    pub table_config: TableConfig,
    deck: Deck,
    pub seats: Vec<SeatState>,
    pub community_cards: Vec<CardDto>,
    pub street: Street,
    pub dealer_idx: usize,
    /// Index into `seats` of the current actor.
    current_actor_idx: Option<usize>,
    /// The current highest bet on this street.
    pub current_bet: Chips,
    /// The minimum raise size (equals big blind initially, increases to last raise increment).
    pub min_raise_size: Chips,
    /// Total amount bet by folded players (already in the pot but not tracked per-player).
    pub folded_bets: Chips,
    /// Whether the hand is complete.
    pub complete: bool,
}

impl HandState {
    /// Create a new hand with the given players.
    /// `players` should be ordered by seat position.
    /// `dealer_idx` is the index into `players` for the dealer button.
    pub fn new(
        hand_number: u64,
        table_config: TableConfig,
        players: Vec<(BotId, String, Chips, SeatIndex)>,
        dealer_idx: usize,
        seed: Option<u64>,
    ) -> Self {
        let seats: Vec<SeatState> = players
            .into_iter()
            .map(|(bot_id, name, stack, seat)| SeatState {
                seat,
                bot_id,
                name,
                stack,
                hole_cards: None,
                total_bet: Chips::ZERO,
                street_bet: Chips::ZERO,
                folded: false,
                all_in: false,
                acted_this_street: false,
            })
            .collect();

        let deck = match seed {
            Some(s) => Deck::new_seeded(s),
            None => Deck::new_shuffled(),
        };

        Self {
            hand_id: HandId::new(),
            hand_number,
            table_config: table_config.clone(),
            deck,
            seats,
            community_cards: Vec::new(),
            street: Street::Preflop,
            dealer_idx,
            current_actor_idx: None,
            current_bet: Chips::ZERO,
            min_raise_size: table_config.big_blind,
            folded_bets: Chips::ZERO,
            complete: false,
        }
    }

    /// Post blinds and deal hole cards. Returns events.
    pub fn deal_preflop(&mut self) -> Vec<HandEvent> {
        let mut events = Vec::new();
        let n = self.seats.len();
        assert!(n >= 2, "Need at least 2 players");

        // Post blinds
        let (sb_idx, bb_idx) = if n == 2 {
            // Heads-up: dealer is SB, other is BB
            (self.dealer_idx, (self.dealer_idx + 1) % n)
        } else {
            ((self.dealer_idx + 1) % n, (self.dealer_idx + 2) % n)
        };

        let sb = self.table_config.small_blind;
        let bb = self.table_config.big_blind;

        self.post_blind(sb_idx, sb);
        self.post_blind(bb_idx, bb);

        self.current_bet = bb;

        events.push(HandEvent::BlindsPosted {
            small_blind_seat: self.seats[sb_idx].seat,
            big_blind_seat: self.seats[bb_idx].seat,
        });

        // Deal hole cards
        for seat in &mut self.seats {
            let c1 = self.deck.deal_one().expect("deck has cards");
            let c2 = self.deck.deal_one().expect("deck has cards");
            seat.hole_cards = Some([c1, c2]);
        }
        events.push(HandEvent::CardsDealt);

        // Set first actor preflop: left of BB (or SB in heads-up)
        let first_actor = if n == 2 {
            sb_idx // Heads-up: SB acts first preflop
        } else {
            (bb_idx + 1) % n
        };

        self.current_actor_idx = Some(self.find_next_active_non_allin(first_actor));

        events
    }

    fn post_blind(&mut self, idx: usize, amount: Chips) {
        let seat = &mut self.seats[idx];
        if seat.stack <= amount {
            let all_in_amount = seat.stack;
            seat.stack = Chips::ZERO;
            seat.all_in = true;
            seat.total_bet = all_in_amount;
            seat.street_bet = all_in_amount;
        } else {
            seat.stack = seat.stack - amount;
            seat.total_bet = amount;
            seat.street_bet = amount;
        }
        // Blind posting does NOT count as a voluntary action
    }

    /// Get the seat index of the current actor, or None if no action needed.
    pub fn current_actor(&self) -> Option<SeatIndex> {
        self.current_actor_idx.map(|idx| self.seats[idx].seat)
    }

    /// Get valid actions for the current actor.
    pub fn valid_actions(&self) -> Option<ValidActions> {
        let idx = self.current_actor_idx?;
        let seat = &self.seats[idx];

        if seat.folded || seat.all_in || self.complete {
            return None;
        }

        let to_call = self.current_bet.saturating_sub(seat.street_bet);
        let can_call = to_call > Chips::ZERO && seat.stack > Chips::ZERO;
        let can_check = to_call == Chips::ZERO;

        // Minimum raise: current_bet + min_raise_size as total street bet
        let min_raise_total = self.current_bet + self.min_raise_size;
        let min_raise_additional = min_raise_total.saturating_sub(seat.street_bet);
        let can_raise = seat.stack > to_call && self.active_non_allin_count() > 1;

        let max_raise = seat.stack;

        Some(ValidActions {
            can_fold: true,
            can_check,
            can_call,
            call_amount: std::cmp::min(to_call, seat.stack),
            can_raise,
            min_raise: if can_raise {
                std::cmp::min(min_raise_additional, seat.stack)
            } else {
                Chips::ZERO
            },
            max_raise,
            can_all_in: seat.stack > Chips::ZERO,
        })
    }

    /// Apply a player action. Returns events.
    pub fn apply_action(
        &mut self,
        seat: SeatIndex,
        action: PlayerAction,
    ) -> Result<Vec<HandEvent>, GameError> {
        let idx = self.current_actor_idx.ok_or(GameError::NotYourTurn)?;

        if self.seats[idx].seat != seat {
            return Err(GameError::NotYourTurn);
        }

        let valid = self.valid_actions().ok_or(GameError::NotYourTurn)?;
        if !valid.is_valid(&action) {
            return Err(GameError::InvalidAction {
                reason: format!("Action {:?} is not valid in current state", action),
            });
        }

        let mut events = Vec::new();
        let mut is_raise = false;

        let (applied_action, amount) = match action {
            PlayerAction::Fold => {
                self.seats[idx].folded = true;
                self.folded_bets += self.seats[idx].total_bet;
                (PlayerAction::Fold, Chips::ZERO)
            }
            PlayerAction::Check => {
                (PlayerAction::Check, Chips::ZERO)
            }
            PlayerAction::Call => {
                let to_call = self.current_bet.saturating_sub(self.seats[idx].street_bet);
                let actual = std::cmp::min(to_call, self.seats[idx].stack);
                self.seats[idx].stack = self.seats[idx].stack - actual;
                self.seats[idx].street_bet += actual;
                self.seats[idx].total_bet += actual;
                if self.seats[idx].stack == Chips::ZERO {
                    self.seats[idx].all_in = true;
                }
                (PlayerAction::Call, actual)
            }
            PlayerAction::Bet { amount } | PlayerAction::Raise { amount } => {
                let actual = std::cmp::min(amount, self.seats[idx].stack);
                let new_street_bet = self.seats[idx].street_bet + actual;

                if new_street_bet > self.current_bet {
                    let raise_increment = new_street_bet - self.current_bet;
                    if raise_increment > self.min_raise_size {
                        self.min_raise_size = raise_increment;
                    }
                    self.current_bet = new_street_bet;
                    is_raise = true;
                }

                self.seats[idx].stack = self.seats[idx].stack - actual;
                self.seats[idx].street_bet += actual;
                self.seats[idx].total_bet += actual;

                if self.seats[idx].stack == Chips::ZERO {
                    self.seats[idx].all_in = true;
                }
                (action, actual)
            }
            PlayerAction::AllIn => {
                let actual = self.seats[idx].stack;
                let new_street_bet = self.seats[idx].street_bet + actual;

                if new_street_bet > self.current_bet {
                    let raise_increment = new_street_bet - self.current_bet;
                    if raise_increment > self.min_raise_size {
                        self.min_raise_size = raise_increment;
                    }
                    self.current_bet = new_street_bet;
                    is_raise = true;
                }

                self.seats[idx].stack = Chips::ZERO;
                self.seats[idx].street_bet += actual;
                self.seats[idx].total_bet += actual;
                self.seats[idx].all_in = true;
                (PlayerAction::AllIn, actual)
            }
        };

        self.seats[idx].acted_this_street = true;

        // If this was a raise, reset acted flags for all OTHER active non-allin players
        // (they need another chance to act)
        if is_raise {
            for i in 0..self.seats.len() {
                if i != idx && !self.seats[i].folded && !self.seats[i].all_in {
                    self.seats[i].acted_this_street = false;
                }
            }
        }

        events.push(HandEvent::ActionApplied {
            seat,
            action: applied_action,
            amount,
            pot: self.pot_total(),
        });

        // Check if hand is over (only one player left)
        if self.active_count() == 1 {
            events.extend(self.finish_hand());
            return Ok(events);
        }

        // Check if betting round is complete
        if self.is_street_complete() {
            if self.should_deal_remaining() {
                events.extend(self.deal_remaining_streets());
                events.extend(self.finish_hand());
            } else {
                events.extend(self.advance_street());
            }
        } else {
            // Move to next active non-allin player
            let next_idx = (idx + 1) % self.seats.len();
            self.current_actor_idx = Some(self.find_next_active_non_allin(next_idx));
        }

        Ok(events)
    }

    /// A street is complete when every active non-all-in player has acted
    /// at least once AND all bets are matched.
    fn is_street_complete(&self) -> bool {
        let all_acted_and_matched = self.seats.iter().all(|s| {
            s.folded
                || s.all_in
                || (s.acted_this_street && s.street_bet == self.current_bet)
        });
        all_acted_and_matched
    }

    fn should_deal_remaining(&self) -> bool {
        self.active_non_allin_count() <= 1
    }

    fn deal_remaining_streets(&mut self) -> Vec<HandEvent> {
        let mut events = Vec::new();
        loop {
            match self.street {
                Street::Preflop => {
                    self.street = Street::Flop;
                    let cards = self.deck.deal(3);
                    self.community_cards.extend(cards.clone());
                    events.push(HandEvent::StreetAdvanced {
                        street: Street::Flop,
                        cards,
                    });
                }
                Street::Flop => {
                    self.street = Street::Turn;
                    let cards = self.deck.deal(1);
                    self.community_cards.extend(cards.clone());
                    events.push(HandEvent::StreetAdvanced {
                        street: Street::Turn,
                        cards,
                    });
                }
                Street::Turn => {
                    self.street = Street::River;
                    let cards = self.deck.deal(1);
                    self.community_cards.extend(cards.clone());
                    events.push(HandEvent::StreetAdvanced {
                        street: Street::River,
                        cards,
                    });
                }
                Street::River | Street::Showdown => break,
            }
        }
        self.street = Street::Showdown;
        events
    }

    fn advance_street(&mut self) -> Vec<HandEvent> {
        let mut events = Vec::new();

        // Reset street bets and acted flags
        for seat in &mut self.seats {
            seat.street_bet = Chips::ZERO;
            seat.acted_this_street = false;
        }
        self.current_bet = Chips::ZERO;
        self.min_raise_size = self.table_config.big_blind;

        match self.street {
            Street::Preflop => {
                self.street = Street::Flop;
                let cards = self.deck.deal(3);
                self.community_cards.extend(cards.clone());
                events.push(HandEvent::StreetAdvanced {
                    street: Street::Flop,
                    cards,
                });
            }
            Street::Flop => {
                self.street = Street::Turn;
                let cards = self.deck.deal(1);
                self.community_cards.extend(cards.clone());
                events.push(HandEvent::StreetAdvanced {
                    street: Street::Turn,
                    cards,
                });
            }
            Street::Turn => {
                self.street = Street::River;
                let cards = self.deck.deal(1);
                self.community_cards.extend(cards.clone());
                events.push(HandEvent::StreetAdvanced {
                    street: Street::River,
                    cards,
                });
            }
            Street::River => {
                self.street = Street::Showdown;
                events.extend(self.finish_hand());
                return events;
            }
            Street::Showdown => {}
        }

        // Set first actor post-flop: first active non-allin player left of dealer
        let n = self.seats.len();
        let first = (self.dealer_idx + 1) % n;
        let actor = self.find_next_active_non_allin(first);
        self.current_actor_idx = Some(actor);

        events
    }

    fn finish_hand(&mut self) -> Vec<HandEvent> {
        self.complete = true;
        self.current_actor_idx = None;

        let winners = self.calculate_winners();
        for w in &winners {
            let idx = self.seats.iter().position(|s| s.seat == w.seat).unwrap();
            self.seats[idx].stack += w.amount_won;
        }

        vec![HandEvent::HandComplete { winners }]
    }

    fn calculate_winners(&self) -> Vec<Winner> {
        let active_seats: Vec<&SeatState> = self.seats.iter()
            .filter(|s| !s.folded)
            .collect();

        // If only one player remains, they win everything
        if active_seats.len() == 1 {
            let winner = active_seats[0];
            let total = self.pot_total();
            return vec![Winner {
                seat: winner.seat,
                amount_won: total,
                hand_description: "last_player_standing".to_string(),
                hole_cards: winner.hole_cards.unwrap(),
            }];
        }

        // Build contributions for pot calculation (only non-folded players)
        let contributions: Vec<(SeatIndex, Chips)> = self.seats.iter()
            .filter(|s| !s.folded)
            .map(|s| (s.seat, s.total_bet))
            .collect();

        let pots = calculate_pots(&contributions);

        let mut total_folded = self.folded_bets;

        let mut awarded: std::collections::HashMap<SeatIndex, Chips> = std::collections::HashMap::new();
        let mut winner_info: std::collections::HashMap<SeatIndex, (String, [CardDto; 2])> = std::collections::HashMap::new();

        for (pot_idx, pot) in pots.iter().enumerate() {
            let mut pot_amount = pot.amount;
            if pot_idx == 0 {
                pot_amount += total_folded;
                total_folded = Chips::ZERO;
            }

            // Find the best hand among eligible players
            let mut best_rank = None;
            let mut best_seats = Vec::new();

            for &eligible_seat in &pot.eligible {
                let seat_state = self.seats.iter().find(|s| s.seat == eligible_seat).unwrap();
                let hole = seat_state.hole_cards.unwrap();
                let rank = evaluator::evaluate_hand(&hole, &self.community_cards);

                match &best_rank {
                    None => {
                        best_rank = Some(rank.clone());
                        best_seats = vec![(eligible_seat, hole, rank.description.clone())];
                    }
                    Some(best) => {
                        use std::cmp::Ordering;
                        match rank.cmp(best) {
                            Ordering::Greater => {
                                best_rank = Some(rank.clone());
                                best_seats = vec![(eligible_seat, hole, rank.description.clone())];
                            }
                            Ordering::Equal => {
                                best_seats.push((eligible_seat, hole, rank.description.clone()));
                            }
                            Ordering::Less => {}
                        }
                    }
                }
            }

            // Split pot among winners
            let share = Chips(pot_amount.0 / best_seats.len() as u64);
            let remainder = Chips(pot_amount.0 % best_seats.len() as u64);

            for (i, (seat, hole, desc)) in best_seats.iter().enumerate() {
                let amount = if i == 0 { share + remainder } else { share };
                *awarded.entry(*seat).or_insert(Chips::ZERO) += amount;
                winner_info.entry(*seat).or_insert_with(|| (desc.clone(), *hole));
            }
        }

        awarded.iter().map(|(&seat, &amount)| {
            let (desc, hole) = winner_info.get(&seat).unwrap().clone();
            Winner {
                seat,
                amount_won: amount,
                hand_description: desc,
                hole_cards: hole,
            }
        }).collect()
    }

    /// Get total pot amount.
    pub fn pot_total(&self) -> Chips {
        let active_bets: Chips = self.seats.iter()
            .filter(|s| !s.folded)
            .fold(Chips::ZERO, |acc, s| acc + s.total_bet);
        active_bets + self.folded_bets
    }

    /// Count of non-folded players.
    fn active_count(&self) -> usize {
        self.seats.iter().filter(|s| !s.folded).count()
    }

    /// Count of non-folded, non-all-in players.
    fn active_non_allin_count(&self) -> usize {
        self.seats.iter().filter(|s| !s.folded && !s.all_in).count()
    }

    /// Find the next active (non-folded) player starting from `start`.
    fn find_next_active(&self, start: usize) -> usize {
        let n = self.seats.len();
        for i in 0..n {
            let idx = (start + i) % n;
            if !self.seats[idx].folded {
                return idx;
            }
        }
        start
    }

    /// Find the next active non-folded, non-all-in player.
    fn find_next_active_non_allin(&self, start: usize) -> usize {
        let n = self.seats.len();
        for i in 0..n {
            let idx = (start + i) % n;
            if !self.seats[idx].folded && !self.seats[idx].all_in {
                return idx;
            }
        }
        self.find_next_active(start)
    }

    /// Get a player view for a specific seat.
    pub fn player_view(&self, seat: SeatIndex) -> Option<crate::protocol::PlayerView> {
        let seat_state = self.seats.iter().find(|s| s.seat == seat)?;

        let players = self.seats.iter().map(|s| crate::protocol::PlayerInfo {
            seat: s.seat,
            name: s.name.clone(),
            stack: s.stack,
        }).collect();

        Some(crate::protocol::PlayerView {
            table_id: TableId::new(), // Will be set by the table actor
            hand_id: self.hand_id,
            hand_number: self.hand_number,
            your_seat: seat,
            your_cards: seat_state.hole_cards?,
            your_stack: seat_state.stack,
            community_cards: self.community_cards.clone(),
            pot: self.pot_total(),
            street: self.street,
            dealer_seat: self.seats[self.dealer_idx].seat,
            players,
        })
    }

    /// Check if the hand is complete.
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// Get stack for a given seat index.
    pub fn stack_for_seat(&self, seat: SeatIndex) -> Option<Chips> {
        self.seats.iter().find(|s| s.seat == seat).map(|s| s.stack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_players(n: usize) -> Vec<(BotId, String, Chips, SeatIndex)> {
        (0..n)
            .map(|i| (BotId::new(), format!("Bot{}", i), Chips(10000), i as SeatIndex))
            .collect()
    }

    fn default_config() -> TableConfig {
        TableConfig {
            small_blind: Chips(50),
            big_blind: Chips(100),
            ..TableConfig::default()
        }
    }

    #[test]
    fn two_players_check_to_showdown() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));

        let events = hand.deal_preflop();
        assert!(events.iter().any(|e| matches!(e, HandEvent::BlindsPosted { .. })));
        assert!(events.iter().any(|e| matches!(e, HandEvent::CardsDealt)));

        // Heads-up: dealer/SB (seat 0) acts first preflop
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 0);

        // SB calls (50 more to match BB)
        hand.apply_action(0, PlayerAction::Call).unwrap();

        // BB gets option to check or raise
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 1);
        hand.apply_action(1, PlayerAction::Check).unwrap();

        // Should advance to flop
        assert_eq!(hand.street, Street::Flop);

        // Flop: BB (seat 1) acts first (first active left of dealer)
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 1);

        // Both check on flop
        hand.apply_action(1, PlayerAction::Check).unwrap();
        hand.apply_action(0, PlayerAction::Check).unwrap();
        assert_eq!(hand.street, Street::Turn);

        // Both check on turn
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 1);
        hand.apply_action(1, PlayerAction::Check).unwrap();
        hand.apply_action(0, PlayerAction::Check).unwrap();
        assert_eq!(hand.street, Street::River);

        // Both check on river
        hand.apply_action(1, PlayerAction::Check).unwrap();
        let events = hand.apply_action(0, PlayerAction::Check).unwrap();
        assert!(hand.is_complete());

        let complete_event = events.iter().find(|e| matches!(e, HandEvent::HandComplete { .. }));
        assert!(complete_event.is_some());

        // Total chips should be conserved
        let total: u64 = hand.seats.iter().map(|s| s.stack.0).sum();
        assert_eq!(total, 20000);
    }

    #[test]
    fn fold_preflop() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // SB folds
        let events = hand.apply_action(0, PlayerAction::Fold).unwrap();
        assert!(hand.is_complete());

        // BB wins
        let complete = events.iter().find_map(|e| match e {
            HandEvent::HandComplete { winners } => Some(winners),
            _ => None,
        }).unwrap();
        assert_eq!(complete.len(), 1);
        assert_eq!(complete[0].seat, 1);
        assert_eq!(complete[0].amount_won, Chips(150));

        let total: u64 = hand.seats.iter().map(|s| s.stack.0).sum();
        assert_eq!(total, 20000);
    }

    #[test]
    fn raise_and_call() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // SB raises to 300 total (puts in 250 more on top of 50 blind)
        hand.apply_action(0, PlayerAction::Raise { amount: Chips(250) }).unwrap();
        assert!(!hand.is_complete());

        // BB calls (200 more to match 300)
        hand.apply_action(1, PlayerAction::Call).unwrap();
        assert_eq!(hand.street, Street::Flop);
        assert_eq!(hand.pot_total(), Chips(600));
    }

    #[test]
    fn three_players_one_folds() {
        let players = make_players(3);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // In 3-player: dealer=0, SB=1, BB=2
        // Pre-flop action starts at (BB+1)%3 = 0
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 0);

        // Seat 0 (UTG) folds
        hand.apply_action(0, PlayerAction::Fold).unwrap();

        // SB (seat 1) calls
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 1);
        hand.apply_action(1, PlayerAction::Call).unwrap();

        // BB (seat 2) checks (option)
        let actor = hand.current_actor().unwrap();
        assert_eq!(actor, 2);
        hand.apply_action(2, PlayerAction::Check).unwrap();

        assert_eq!(hand.street, Street::Flop);
        assert_eq!(hand.active_count(), 2);
    }

    #[test]
    fn all_in_heads_up() {
        let players = vec![
            (BotId::new(), "Bot0".to_string(), Chips(500), 0),
            (BotId::new(), "Bot1".to_string(), Chips(10000), 1),
        ];
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // SB goes all-in (450 more, total 500)
        hand.apply_action(0, PlayerAction::AllIn).unwrap();
        assert!(!hand.is_complete());

        // BB calls
        hand.apply_action(1, PlayerAction::Call).unwrap();

        // Hand should run to completion (deal remaining cards)
        assert!(hand.is_complete());

        // Total chips conserved
        let total: u64 = hand.seats.iter().map(|s| s.stack.0).sum();
        assert_eq!(total, 10500);
    }

    #[test]
    fn invalid_action_returns_error() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // SB tries to check (but faces a bet)
        let result = hand.apply_action(0, PlayerAction::Check);
        assert!(result.is_err());
    }

    #[test]
    fn wrong_player_returns_error() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // BB tries to act when it's SB's turn
        let result = hand.apply_action(1, PlayerAction::Fold);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), GameError::NotYourTurn));
    }

    #[test]
    fn pot_total_tracks_correctly() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // After blinds: SB=50, BB=100 -> pot=150
        assert_eq!(hand.pot_total(), Chips(150));

        // SB calls (puts in 50 more) -> pot=200
        hand.apply_action(0, PlayerAction::Call).unwrap();
        assert_eq!(hand.pot_total(), Chips(200));
    }

    #[test]
    fn player_view_hides_opponent_cards() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        let view0 = hand.player_view(0).unwrap();
        let view1 = hand.player_view(1).unwrap();

        assert_ne!(view0.your_cards, view1.your_cards);
        assert_eq!(view0.your_seat, 0);
        assert_eq!(view1.your_seat, 1);

        assert_eq!(view0.pot, view1.pot);
        assert_eq!(view0.community_cards, view1.community_cards);
    }

    #[test]
    fn reraise_scenario() {
        let players = make_players(2);
        let config = default_config();
        let mut hand = HandState::new(1, config, players, 0, Some(42));
        hand.deal_preflop();

        // SB raises to 300 (250 additional)
        hand.apply_action(0, PlayerAction::Raise { amount: Chips(250) }).unwrap();
        // BB re-raises to 600 (500 additional: was at 100, need 300 to call + 200 raise)
        hand.apply_action(1, PlayerAction::Raise { amount: Chips(500) }).unwrap();
        // SB calls (300 more to match 600)
        hand.apply_action(0, PlayerAction::Call).unwrap();
        assert_eq!(hand.street, Street::Flop);
        assert_eq!(hand.pot_total(), Chips(1200));
    }
}
