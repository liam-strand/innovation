//! Between the engine's types and the notation's.
//!
//! The notation covers all expansions and up to ten players, so reading it can
//! fail where writing can't.

use crate::cards::CardId;
use crate::decision::Choice;
use crate::event::{Do, Place, Step};
use crate::notation::ast;
use crate::state::Zone;
use crate::types::Player;

pub const ONLY_BASE: &str = "only the base set is supported so far";
pub const ONLY_2_OR_3: &str = "only 2 or 3 players are supported so far";

pub fn code(id: CardId) -> ast::CardCode {
    ast::CardCode {
        set: ast::Set::Base,
        number: id.def().number as u16,
    }
}

/// The base card with this code.
pub fn card_id(code: ast::CardCode) -> Result<CardId, String> {
    if code.set != ast::Set::Base {
        return Err(format!("{code}: {ONLY_BASE}"));
    }
    CardId::from_number(code.number).ok_or(format!("there is no card {code}"))
}

pub fn hidden(age: u8) -> ast::Thing {
    ast::Thing::Hidden(ast::Back { set: None, age })
}

pub fn seat(player: Player) -> ast::Seat {
    ast::Seat(player.seat())
}

pub fn player(seat: ast::Seat) -> Result<Player, String> {
    Player::from_seat(seat.0).ok_or(format!("{seat}: {ONLY_2_OR_3}"))
}

pub fn zone(zone: Zone) -> ast::Zone {
    match zone {
        Zone::Deck(_) => ast::Zone::Deck,
        Zone::Available => ast::Zone::Available,
        Zone::Junk => ast::Zone::Junk,
        Zone::Hand(_) => ast::Zone::Hand,
        Zone::Score(_) => ast::Zone::Score,
        Zone::Achievements(_) => ast::Zone::Achievements,
        Zone::Pile(..) => ast::Zone::Board,
    }
}

/// How the notation writes a [`Do`].
pub enum Wording {
    Verb(ast::Verb),
    TransferTo(ast::Place),
    Give,
    Take,
    SelfExecute,
}

pub fn wording(how: Do) -> Wording {
    Wording::Verb(match how {
        Do::Meld => ast::Verb::Meld,
        Do::Tuck => ast::Verb::Tuck,
        Do::Score => ast::Verb::Score,
        Do::Return => ast::Verb::Return,
        Do::Junk => ast::Verb::Junk,
        Do::Achieve => ast::Verb::Achieve,
        Do::Reveal => ast::Verb::Reveal,
        Do::Give(_) => return Wording::Give,
        Do::Take(_) => return Wording::Take,
        Do::SelfExecute => return Wording::SelfExecute,
        Do::Transfer(place) => {
            let (player, zone) = match place {
                Place::Hand(p) => (p, ast::Zone::Hand),
                Place::Score(p) => (p, ast::Zone::Score),
                Place::Board(p) => (p, ast::Zone::Board),
            };
            return Wording::TransferTo(ast::Place {
                player: Some(seat(player)),
                zone: Some(zone),
            });
        }
    })
}

/// How the notation writes a choice. `None` if what follows shows it instead.
pub fn choice(choice: Choice) -> Option<ast::Choice> {
    Some(match choice {
        Choice::Color(color) => ast::Choice::Color(color),
        Choice::Number(n) => ast::Choice::Number(n.into()),
        Choice::Player(player) => ast::Choice::Player(seat(player)),
        Choice::Icon(icon) => ast::Choice::Icon(icon.name().into()),
        Choice::Yes => ast::Choice::Yes,
        _ => return None,
    })
}

pub fn block_header(step: Step) -> (ast::BlockKind, Option<ast::Label>) {
    match step {
        Step::Normal(n) => (ast::BlockKind::Normal, Some(ast::Label::Effect(n))),
        Step::Demand(n) => (ast::BlockKind::Demand, Some(ast::Label::Effect(n))),
        Step::FreeDraw => (ast::BlockKind::FreeDraw, None),
        Step::Aside => unreachable!("an aside isn't a block"),
    }
}
