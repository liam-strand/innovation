//! What is printed on the cards.
//!
//! Everything about a card lives in one [`CardDef`]. A game holds only small
//! [`CardId`]s that point here.

use crate::fx::{Flow, Fx};
use std::fmt;

mod age01;
mod age02;
mod age03;
mod age04;
mod age05;
mod age06;
mod age07;
mod age08;
mod age09;
mod age10;
mod age11;

/// Everything a file of card definitions needs.
mod prelude {
    pub use super::CardDef;
    pub use super::Color::*;
    pub use super::Effect::*;
    pub use super::Icon::*;
    #[allow(unused_imports)]
    pub use crate::fx::Do::*;
    #[allow(unused_imports)]
    pub use crate::state::{Special::*, Splay};
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl Color {
    pub const ALL: [Color; 5] = [
        Color::Red,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Purple,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Authority,
    Concept,
    Health,
    Industry,
    Efficiency,
    Prosperity,
    Avatar,
}

impl Icon {
    pub const ALL: [Icon; 7] = [
        Icon::Authority,
        Icon::Concept,
        Icon::Health,
        Icon::Industry,
        Icon::Efficiency,
        Icon::Prosperity,
        Icon::Avatar,
    ];
}

/// Carries out an effect for one player.
pub type Run = fn(&mut Fx) -> Flow;

pub enum Effect {
    /// Shared with every player who has enough of the featured icon.
    Normal(Run),
    /// "I demand": carried out by each vulnerable opponent.
    Demand(Run),
    /// Not written yet. Kept so the card's shape is right: some rules count
    /// cards with demand effects.
    Todo,
    TodoDemand,
}

impl Effect {
    pub fn is_demand(&self) -> bool {
        matches!(self, Effect::Demand(_) | Effect::TodoDemand)
    }

    pub fn run(&self) -> Option<Run> {
        match self {
            Effect::Normal(run) | Effect::Demand(run) => Some(*run),
            Effect::Todo | Effect::TodoDemand => None,
        }
    }
}

pub struct CardDef {
    pub number: u8,
    pub name: &'static str,
    pub age: u8,
    pub color: Color,
    /// Top left, then bottom left, middle and right. `None` is the picture.
    pub icons: [Option<Icon>; 4],
    pub featured: Icon,
    pub effects: &'static [Effect],
}

impl CardDef {
    pub fn has(&self, icon: Icon) -> bool {
        self.icons.contains(&Some(icon))
    }

    pub fn has_demand(&self) -> bool {
        self.effects.iter().any(Effect::is_demand)
    }

    /// Whether the engine can carry out this card's dogma yet.
    pub fn is_playable(&self) -> bool {
        self.effects.iter().all(|e| e.run().is_some())
    }
}

/// How many cards are in the base set.
pub const COUNT: usize = 115;
pub const MAX_AGE: u8 = 11;

/// A card of the base set. `CardId(0)` is B001.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardId(pub(crate) u8);

impl CardId {
    pub fn all() -> impl Iterator<Item = CardId> {
        (0..COUNT as u8).map(CardId)
    }

    /// The card with this printed number, 1 to 115.
    pub fn from_number(number: u16) -> Option<CardId> {
        (1..=COUNT as u16)
            .contains(&number)
            .then(|| CardId(number as u8 - 1))
    }

    pub fn def(self) -> &'static CardDef {
        // Age 1 has 15 cards and every other age 10, numbered in order.
        let n = self.0 as usize;
        let (age, i) = if n < 15 {
            (0, n)
        } else {
            ((n - 5) / 10, (n - 5) % 10)
        };
        &BY_AGE[age][i]
    }
}

impl fmt::Display for CardId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "B{:03}", self.0 as u16 + 1)
    }
}

impl fmt::Debug for CardId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self} {}", self.def().name)
    }
}

static BY_AGE: [&[CardDef]; 11] = [
    &age01::CARDS,
    &age02::CARDS,
    &age03::CARDS,
    &age04::CARDS,
    &age05::CARDS,
    &age06::CARDS,
    &age07::CARDS,
    &age08::CARDS,
    &age09::CARDS,
    &age10::CARDS,
    &age11::CARDS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_are_in_printed_order() {
        for id in CardId::all() {
            assert_eq!(id.def().number, id.0 + 1);
        }
        assert_eq!(BY_AGE.iter().map(|a| a.len()).sum::<usize>(), COUNT);
    }

    /// Facts from the rulebook (p 6) that catch a misread icon.
    #[test]
    fn printed_icons_are_consistent() {
        for id in CardId::all() {
            let def = id.def();
            let count = |i| def.icons.iter().filter(|&&x| x == Some(i)).count();
            assert_eq!(def.icons.iter().flatten().count(), 3, "{id:?}");
            for icon in Icon::ALL {
                assert!(count(icon) <= count(def.featured), "{id:?}");
            }
            assert!(!def.effects.is_empty(), "{id:?}");
        }
    }
}
