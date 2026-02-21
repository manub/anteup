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
