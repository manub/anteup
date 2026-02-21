use crate::types::{Chips, SeatIndex};

/// A pot (main or side) with eligible players.
#[derive(Debug, Clone)]
pub struct Pot {
    pub amount: Chips,
    pub eligible: Vec<SeatIndex>,
}

/// Calculate main pot and side pots from player contributions.
/// `contributions` is a list of (seat_index, total_bet) for each player still in the hand.
/// Players who folded should NOT be included -- their bets are already in the pot.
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
