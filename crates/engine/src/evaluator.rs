use rs_poker::core::{Hand, Rankable};

use crate::card::CardDto;

/// Description of a poker hand rank for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandRank {
    /// Internal rank value for comparison (higher is better).
    rank_value: u32,
    /// Human-readable description like "one_pair" or "straight_flush".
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
    let cards: Vec<rs_poker::core::Card> = hole_cards
        .iter()
        .chain(community.iter())
        .map(|c| c.to_card())
        .collect();

    let hand = Hand::new_with_cards(cards);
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
