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
        let mut rng = StdRng::from_entropy();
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
