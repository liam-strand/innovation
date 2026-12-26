//! The choices players make.

use crate::event::Do;
use crate::state::Card;
use crate::types::{Color, Icon, Player, Special, Splay};

/// A choice a player has to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub player: Player,
    pub purpose: Purpose,
    /// Never empty.
    pub options: Vec<Opt>,
    /// Whether this only settles the order in which some cards are handled, and
    /// makes no difference. [`crate::Game::play`] doesn't bother players with
    /// it, but a log can have any order.
    pub any_order: bool,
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
    /// Whether to do what the card says they may do.
    May,
    /// Which value of card.
    Value,
    /// Which of the numbered alternatives on the card, counting from 1.
    Alternative,
    Color,
    Player,
    Icon,
    /// Which special achievement to junk, or to make available if it's junked.
    Special,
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
    /// A value, or the number of an alternative.
    Number(u8),
    Player(Player),
    Icon(Icon),
    Special(Special),
    Yes,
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
            _ => None,
        }
    }
}
