//! Positions in the notation, to and from game states.

use crate::cards::CardId;
use crate::game::Game;
use crate::notation::ast::{self, Back, CardCode, Contents, Pile, PlayerState, Set, Thing};
use crate::rules::ActionKind;
use crate::state::{Card, End, Player, Special, SpecialPlace, State, Viewer, Zone};
use crate::view::Front;

pub(crate) fn code(id: CardId) -> CardCode {
    CardCode {
        set: Set::Base,
        number: id.def().number as u16,
    }
}

/// The base card with this code.
pub(crate) fn card_id(code: CardCode) -> Result<CardId, String> {
    if code.set != Set::Base {
        return Err(format!("{code}: only the base set is supported so far"));
    }
    CardId::from_number(code.number).ok_or(format!("there is no card {code}"))
}

pub(crate) fn hidden(age: u8) -> Thing {
    Thing::Hidden(Back { set: None, age })
}

pub(crate) fn seat(player: Player) -> ast::Seat {
    ast::Seat(player.seat())
}

pub(crate) fn player(seat: ast::Seat) -> Result<Player, String> {
    Player::from_seat(seat.0).ok_or(format!("{seat}: only 2 or 3 players are supported so far"))
}

impl Game {
    /// The position as this viewer knows it.
    pub fn position(&self, viewer: Viewer) -> ast::Position {
        let view = self.view(viewer);
        let thing = |f: &Front| match f {
            Front::Known(id) => Thing::Card(code(*id)),
            Front::Hidden(age) => hidden(*age),
        };
        let special = |s: &Special| Thing::Special(s.name().to_string());
        let contents =
            |zone, things: Vec<Thing>| (!things.is_empty()).then_some(Contents { zone, things });

        // The player who went first comes first.
        let n = view.players.len();
        let first = self.state().first.0 as usize;
        let players = (0..n).map(|i| &view.players[(first + i) % n]);
        let players = players.filter(|p| !p.has_lost).map(|p| PlayerState {
            player: seat(p.player),
            piles: (p.board.iter())
                .map(|pile| Pile {
                    color: pile.color,
                    splay: pile.splay,
                    cards: pile.cards.iter().map(|&id| code(id)).collect(),
                })
                .collect(),
            contents: [
                contents(ast::Zone::Hand, p.hand.iter().map(thing).collect()),
                contents(ast::Zone::Score, p.score_pile.iter().map(thing).collect()),
                contents(
                    ast::Zone::Achievements,
                    (p.achievements.iter().map(|&a| hidden(a)))
                        .chain(p.specials.iter().map(special))
                        .collect(),
                ),
            ]
            .into_iter()
            .flatten()
            .collect(),
        });
        let junked = Special::ALL.into_iter();
        let junked = junked.filter(|&s| self.state().special(s) == SpecialPlace::Junked);
        ast::Position {
            round: view.round,
            to_move: seat(view.turn),
            actions_left: (view.actions_left != 2).then_some(view.actions_left),
            players: players.collect(),
            shared: [
                contents(
                    ast::Zone::Available,
                    view.available.iter().map(|&a| hidden(a)).collect(),
                ),
                contents(
                    ast::Zone::Junk,
                    (view.junk.iter().map(thing))
                        .chain(junked.map(|s| special(&s)))
                        .collect(),
                ),
            ]
            .into_iter()
            .flatten()
            .collect(),
        }
    }

    /// Starts from a position. Cards that it doesn't mention are in their
    /// decks, in an unknown order.
    pub fn from_position(position: &ast::Position) -> Result<Game, String> {
        state_from(position).map(|state| Game::begin(state, ActionKind::Turn))
    }
}

fn state_from(position: &ast::Position) -> Result<State, String> {
    let seats: Vec<u8> = position.players.iter().map(|p| p.player.0).collect();
    let n = seats.len() as u8;
    if !(2..=3).contains(&n) {
        return Err("only 2 or 3 players are supported so far".into());
    }
    if (0..n).any(|i| seats[i as usize] != (seats[0] - 1 + i) % n + 1) {
        return Err(format!("the players must be p1 to p{n}, in turn order"));
    }
    let mut state = State::new(n);
    state.first = player(position.players[0].player)?;
    state.round = position.round;
    state.turn = player(position.to_move)?;
    if state.turn.seat() > n {
        return Err(format!("{} isn't in this position", position.to_move));
    }
    state.actions_left = position.actions_left.unwrap_or(2);

    // Named cards go first, so that they can't be used up as unknown ones.
    for named in [true, false] {
        for p in &position.players {
            let owner = player(p.player)?;
            if named {
                for pile in &p.piles {
                    place_pile(&mut state, owner, pile)?;
                }
            }
            for contents in &p.contents {
                let zone = match contents.zone {
                    ast::Zone::Hand => owner.hand(),
                    ast::Zone::Score => owner.score(),
                    ast::Zone::Achievements => Zone::Achievements(owner),
                    other => return Err(format!("{}'s {other} isn't supported", p.player)),
                };
                place_contents(&mut state, zone, &contents.things, named)?;
            }
        }
        for contents in &position.shared {
            let zone = match contents.zone {
                ast::Zone::Available => Zone::Available,
                ast::Zone::Junk => Zone::Junk,
                other => return Err(format!("a shared {other} isn't supported")),
            };
            place_contents(&mut state, zone, &contents.things, named)?;
        }
    }
    Ok(state)
}

fn place_pile(state: &mut State, owner: Player, pile: &Pile) -> Result<(), String> {
    for &code in &pile.cards {
        let id = card_id(code)?;
        if id.def().color != pile.color {
            return Err(format!("{id:?} is {:?}", id.def().color));
        }
        let card = take(state, id)?;
        state.move_card(card, Zone::Pile(owner, pile.color), End::Back);
    }
    if let Some(splay) = pile.splay {
        if pile.cards.len() < 2 {
            return Err("a pile needs two cards to be splayed".into());
        }
        state.set_splay(owner, pile.color, Some(splay));
    }
    Ok(())
}

fn place_contents(
    state: &mut State,
    zone: Zone,
    things: &[Thing],
    named: bool,
) -> Result<(), String> {
    for thing in things {
        let card = match thing {
            Thing::Card(code) if named => take(state, card_id(*code)?)?,
            Thing::Hidden(Back { set: None, age }) if !named => {
                let mut deck = (1..=11)
                    .contains(age)
                    .then(|| state.cards(Zone::Deck(*age)));
                let next = deck
                    .as_mut()
                    .and_then(|d| d.find(|&c| state.identity(c).is_none()));
                next.ok_or(format!("there aren't that many cards of age {age}"))?
            }
            Thing::Special(name) if named => {
                let special = Special::from_name(name);
                let special = special.ok_or(format!("there is no achievement {name}"))?;
                if state.special(special) != SpecialPlace::Available {
                    return Err(format!("{name} is in two places"));
                }
                match zone {
                    Zone::Achievements(p) => {
                        state.set_special(special, SpecialPlace::Claimed(p));
                    }
                    Zone::Junk => state.set_special(special, SpecialPlace::Junked),
                    Zone::Available => {}
                    _ => return Err(format!("{name} can't be there")),
                }
                continue;
            }
            Thing::Unknown => return Err("\"?\" isn't supported: give the age".into()),
            Thing::Hidden(back) if back.set.is_some() => {
                return Err(format!("{back}: only the base set is supported so far"));
            }
            _ => continue,
        };
        state.move_card(card, zone, End::Back);
    }
    Ok(())
}

/// Finds a card for this front and gives it its identity.
fn take(state: &mut State, id: CardId) -> Result<Card, String> {
    if state.find(id).is_some() {
        return Err(format!("{id:?} is in two places"));
    }
    let mut deck = state.cards(Zone::Deck(id.def().age));
    let card = deck.next().expect("a deck can't run out of its own cards");
    state.set_identity(card, Some(id));
    Ok(card)
}
