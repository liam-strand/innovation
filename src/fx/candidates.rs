//! Cards that an effect could apply to.

use crate::cards::{CardDef, CardId};
use crate::decision::{Choice, Opt};
use crate::event::{Do, Place};
use crate::state::{Card, Seen, State};
use crate::types::{Icon, Player};
use std::ops::RangeInclusive;

#[derive(Clone, Copy)]
struct Candidate {
    card: Card,
    def: Option<&'static CardDef>,
    /// Whether it certainly qualifies.
    sure: bool,
}

/// Cards that an effect could apply to.
pub struct Candidates {
    cards: Vec<Candidate>,
    face_down: bool,
    /// Whether what qualifies depends on the fronts of face-down cards.
    private: bool,
}

#[allow(dead_code)]
impl Candidates {
    /// Cards whose fronts are for everybody to see.
    pub fn face_up(state: &State, cards: impl Iterator<Item = Card>) -> Candidates {
        let candidate = |card| Candidate {
            card,
            def: state.identity(card).map(CardId::def),
            sure: true,
        };
        Candidates {
            cards: cards.map(candidate).collect(),
            face_down: false,
            private: false,
        }
    }

    pub fn face_down(state: &State, cards: impl Iterator<Item = Card>) -> Candidates {
        Candidates {
            face_down: true,
            ..Candidates::face_up(state, cards)
        }
    }

    /// Those whose printed side passes a test.
    pub fn filter(mut self, test: impl Fn(&CardDef) -> bool) -> Candidates {
        self.cards.retain_mut(|c| match c.def {
            Some(def) => test(def),
            None => {
                c.sure = false;
                true
            }
        });
        self.private |= self.face_down;
        self
    }

    pub fn with(self, icon: Icon) -> Candidates {
        self.filter(|c| c.has(icon))
    }

    pub fn ages(mut self, ages: RangeInclusive<u8>) -> Candidates {
        self.cards.retain(|c| ages.contains(&c.card.age()));
        self
    }

    pub fn highest(self) -> Candidates {
        self.extreme(u8::max)
    }

    pub fn lowest(self) -> Candidates {
        self.extreme(u8::min)
    }

    /// Those with the best age. A card that may not qualify can't rule out
    /// others, but does make them less sure.
    fn extreme(mut self, better: fn(u8, u8) -> u8) -> Candidates {
        let best = |sure: bool| {
            let cards = self.cards.iter().filter(|c| c.sure == sure);
            cards.map(|c| c.card.age()).reduce(better)
        };
        let (best_sure, best_unsure) = (best(true), best(false));
        let beaten_by = |c: &Candidate, best: Option<u8>| {
            let age = c.card.age();
            best.is_some_and(|best| better(best, age) != age)
        };
        self.cards.retain(|c| !beaten_by(c, best_sure));
        for c in &mut self.cards {
            c.sure &= !beaten_by(c, best_unsure);
        }
        self
    }

    /// The first `n`, such as the top cards of a pile.
    pub fn first(mut self, n: usize) -> Candidates {
        self.cards.truncate(n);
        self
    }

    /// All but the first `n`, such as the cards beneath the top ones.
    pub fn after_first(mut self, n: usize) -> Candidates {
        self.cards.drain(..n.min(self.cards.len()));
        self
    }

    pub fn except(mut self, cards: &[Card]) -> Candidates {
        self.cards.retain(|c| !cards.contains(&c.card));
        self
    }

    /// These and others, such as the cards of several players.
    pub fn and(mut self, mut others: Candidates) -> Candidates {
        self.cards.append(&mut others.cards);
        self.face_down |= others.face_down;
        self.private |= others.private;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn count(&self) -> usize {
        self.cards.len()
    }

    /// The cards themselves. Some may not qualify if we don't know them.
    pub fn cards(&self) -> Vec<Card> {
        self.cards.iter().map(|c| c.card).collect()
    }

    /// The different values, lowest first.
    pub fn values(&self) -> Vec<u8> {
        let mut values: Vec<u8> = self.cards.iter().map(|c| c.card.age()).collect();
        values.sort();
        values.dedup();
        values
    }

    /// The value of the highest card, or 0 without any.
    pub fn highest_value(&self) -> u8 {
        self.values().last().copied().unwrap_or(0)
    }

    /// Whether doing this with all of them comes to the same in any order. It
    /// doesn't if several end up in the same pile or deck.
    pub(super) fn order_is_irrelevant(&self, how: Do) -> bool {
        if self.cards.iter().any(|c| !c.sure) {
            return false;
        }
        match how {
            Do::Return => self.values().len() == self.cards.len(),
            Do::Meld
            | Do::Tuck
            | Do::Transfer(Place::Board(_))
            | Do::Give(Place::Board(_))
            | Do::Take(Place::Board(_)) => {
                let colors: Vec<_> = self.cards.iter().map(|c| c.def.map(|d| d.color)).collect();
                let is_unique = |(i, c): (usize, &_)| !colors[..i].contains(c);
                !colors.contains(&None) && colors.iter().enumerate().all(is_unique)
            }
            Do::Reveal | Do::SelfExecute => false,
            _ => true,
        }
    }

    /// The card, if there is exactly one and it certainly qualifies.
    pub(super) fn only_one(&self) -> Option<Card> {
        match self.cards[..] {
            [only] if only.sure => Some(only.card),
            _ => None,
        }
    }

    pub(super) fn options(&self) -> Vec<Opt> {
        let option = |c: &Candidate| Opt {
            choice: Choice::Card(c.card),
            sure: c.sure,
        };
        self.cards.iter().map(option).collect()
    }

    /// Who can tell that the player could have done this.
    pub(super) fn eligibility_seen_by(&self, player: Player) -> Seen {
        match self.private {
            true => Seen::player(player),
            false => Seen::EVERYONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cards given as an age and, if we know what the card is, its number.
    fn candidates(cards: &[(u8, Option<u16>)]) -> Candidates {
        let card = |&(age, number): &(u8, Option<u16>)| Candidate {
            card: Card(if age == 1 { 0 } else { 10 * age - 5 }),
            def: number.map(|n| CardId::from_number(n).unwrap().def()),
            sure: true,
        };
        Candidates {
            cards: cards.iter().map(card).collect(),
            face_down: true,
            private: false,
        }
    }

    fn ages(c: Candidates) -> Vec<(u8, bool)> {
        c.cards.iter().map(|c| (c.card.age(), c.sure)).collect()
    }

    #[test]
    fn highest_and_lowest_allow_for_unknown_cards() {
        let hand = || candidates(&[(1, None), (2, Some(16)), (3, None), (3, None)]);
        assert_eq!(ages(hand().highest()), [(3, true), (3, true)]);
        assert_eq!(ages(hand().lowest()), [(1, true)]);
        // Construction has authority. The 3s might too, and would beat it; the
        // 1 can't be the highest either way.
        let highest = hand().with(Icon::Authority).highest();
        assert_eq!(ages(highest), [(2, false), (3, false), (3, false)]);
        let lowest = hand().with(Icon::Authority).lowest();
        assert_eq!(ages(lowest), [(1, false), (2, false)]);
        // It has no prosperity, which leaves the unknown ones.
        let highest = hand().with(Icon::Prosperity).highest();
        assert_eq!(ages(highest), [(1, false), (3, false), (3, false)]);
    }
}
