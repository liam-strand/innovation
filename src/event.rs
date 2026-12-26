//! What happened, step by step. Events are what a log records.

use crate::cards::CardId;
use crate::state::{Card, Seen, Zone};
use crate::types::{Color, Player, Special, Splay};

/// What to do with a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Meld,
    Tuck,
    Score,
    Return,
    Junk,
    Achieve,
    Transfer(Place),
}

/// Where a card can be transferred to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Hand(Player),
    Score(Player),
    Board(Player),
}

/// A card as it was when something happened to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub card: Card,
    /// The card's front, if the game knows it at all.
    pub id: Option<CardId>,
    /// Who saw the front.
    pub seen: Seen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The executing player drew a card into their hand.
    Draw(Shown),
    Move {
        how: Do,
        card: Shown,
        from: Zone,
    },
    Reveal(Shown),
    /// The executing player splayed a color on their own board.
    Splay(Color, Splay),
    Claim(Special),
    /// The player turned down something they could have done. Only the players
    /// in `Seen` can tell; for the rest, it may have been impossible.
    Decline(Seen),
    /// A card's dogma begins. Its effects follow, then `DogmaEnd`.
    Dogma(CardId),
    DogmaEnd,
    /// A player starts carrying out some step. Its events follow, then `End`.
    Begin(Player, Step),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The numbered effect of the card, counting from 1.
    Normal(u8),
    Demand(u8),
    /// The free draw for having shared an effect.
    FreeDraw,
    /// Something a player does during another player's turn or effect.
    Aside,
}

impl Event {
    /// Whether this counts as having done something, for sharing purposes
    /// (rulebook p 11): revealing a card does not.
    pub(crate) fn is_change(&self) -> bool {
        matches!(
            self,
            Event::Draw(_) | Event::Move { .. } | Event::Splay(..) | Event::Claim(_)
        )
    }
}
