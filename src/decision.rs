//! The choices players make.

use crate::event::Do;
use crate::state::Card;
use crate::types::{Color, Player, Splay};

/// A choice a player has to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub player: Player,
    pub purpose: Purpose,
    /// Never empty.
    pub options: Vec<Opt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Which of the two starting cards to meld.
    Setup,
    /// What to spend an action on.
    Action,
    /// Which card to do this to.
    Card(Do),
    /// Which color to splay this way.
    Splay(Splay),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opt {
    pub choice: Choice,
    /// False if the choice might turn out to be illegal, because it depends on
    /// a card we can't identify. Always true in a game that isn't a replay.
    pub sure: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    /// Take the Draw action.
    Draw,
    /// Take the Dogma action with this top card.
    Dogma(Card),
    /// Take the Achieve action.
    Achieve(Card),
    /// This card: to meld as an action, or for whatever the effect is about.
    Card(Card),
    Color(Color),
    /// Don't do it, or stop doing it.
    Decline,
}

impl Decision {
    /// The option for making this choice, if there is one.
    pub fn option(&self, choice: Choice) -> Option<Opt> {
        self.options.iter().copied().find(|o| o.choice == choice)
    }
}

impl Opt {
    pub(crate) fn sure(choice: Choice) -> Opt {
        Opt { choice, sure: true }
    }
}

impl Choice {
    pub fn card(self) -> Option<Card> {
        match self {
            Choice::Dogma(card) | Choice::Achieve(card) | Choice::Card(card) => Some(card),
            Choice::Draw | Choice::Color(_) | Choice::Decline => None,
        }
    }
}
