//! Positions in the notation, to and from game states.

use crate::cards::{CardId, MAX_AGE};
use crate::convert::{ONLY_2_OR_3, ONLY_BASE, card_id, code, hidden, player, seat};
use crate::game::Game;
use crate::notation::ast::{self, Back, Contents, Pile, PlayerState, Thing};
use crate::rules::ActionKind;
use crate::state::{Card, End, SpecialPlace, State, Zone};
use crate::types::{PLAYER_COUNTS, Player, Special, Viewer};
use crate::view::{Front, PileView, PlayerView};

impl Game {
    /// The position as this viewer knows it.
    pub fn position(&self, viewer: Viewer) -> ast::Position {
        let view = self.view(viewer);
        // The player who went first comes first.
        let (before, from_first) = view.players.split_at(view.first.index());
        let players = from_first.iter().chain(before).filter(|p| !p.has_lost);
        ast::Position {
            round: view.round,
            to_move: seat(view.turn),
            actions_left: (view.actions_left != 2).then_some(view.actions_left),
            players: players.map(player_state).collect(),
            shared: nonempty([
                (ast::Zone::Available, ages(&view.available)),
                (
                    ast::Zone::Junk,
                    [fronts(&view.junk), specials(&view.junked_specials)].concat(),
                ),
            ]),
        }
    }

    /// Starts from a position. Cards that it doesn't mention are in their
    /// decks, in an unknown order.
    pub fn from_position(position: &ast::Position) -> Result<Game, String> {
        state_from(position).map(|state| Game::begin(state, ActionKind::Turn))
    }
}

fn player_state(p: &PlayerView) -> PlayerState {
    let pile = |pile: &PileView| Pile {
        color: pile.color,
        splay: pile.splay,
        cards: pile.cards.iter().map(|&id| code(id)).collect(),
    };
    PlayerState {
        player: seat(p.player),
        piles: p.board.iter().map(pile).collect(),
        contents: nonempty([
            (ast::Zone::Hand, fronts(&p.hand)),
            (ast::Zone::Score, fronts(&p.score_pile)),
            (
                ast::Zone::Achievements,
                [ages(&p.achievements), specials(&p.specials)].concat(),
            ),
        ]),
    }
}

/// Empty zones aren't written down.
fn nonempty<const N: usize>(zones: [(ast::Zone, Vec<Thing>); N]) -> Vec<Contents> {
    let contents = zones.map(|(zone, things)| Contents { zone, things });
    let nonempty = |c: &Contents| !c.things.is_empty();
    contents.into_iter().filter(nonempty).collect()
}

fn fronts(cards: &[Front]) -> Vec<Thing> {
    let thing = |f: &Front| match f {
        Front::Known(id) => Thing::Card(code(*id)),
        Front::Hidden(age) => hidden(*age),
    };
    cards.iter().map(thing).collect()
}

fn ages(ages: &[u8]) -> Vec<Thing> {
    ages.iter().map(|&age| hidden(age)).collect()
}

fn specials(specials: &[Special]) -> Vec<Thing> {
    let thing = |s: &Special| Thing::Special(s.name().into());
    specials.iter().map(thing).collect()
}

fn state_from(position: &ast::Position) -> Result<State, String> {
    let seats: Vec<u8> = position.players.iter().map(|p| p.player.0).collect();
    let n = seats.len() as u8;
    if !PLAYER_COUNTS.contains(&n) {
        return Err(ONLY_2_OR_3.into());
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
            Thing::Special(name) if named => {
                place_special(state, zone, name)?;
                continue;
            }
            Thing::Hidden(Back { set: None, age }) if !named => take_unknown(state, *age)?,
            Thing::Hidden(back) if back.set.is_some() => {
                return Err(format!("{back}: {ONLY_BASE}"));
            }
            Thing::Unknown => return Err("\"?\" isn't supported: give the age".into()),
            // It's the other kind's turn.
            _ => continue,
        };
        state.move_card(card, zone, End::Back);
    }
    Ok(())
}

fn place_special(state: &mut State, zone: Zone, name: &str) -> Result<(), String> {
    let special = Special::from_name(name).ok_or(format!("there is no achievement {name}"))?;
    if state.special(special) != SpecialPlace::Available {
        return Err(format!("{name} is in two places"));
    }
    let place = match zone {
        Zone::Achievements(p) => SpecialPlace::Claimed(p),
        Zone::Junk => SpecialPlace::Junked,
        Zone::Available => SpecialPlace::Available,
        _ => return Err(format!("{name} can't be there")),
    };
    state.set_special(special, place);
    Ok(())
}

/// Finds a card of this age that hasn't been given an identity.
fn take_unknown(state: &State, age: u8) -> Result<Card, String> {
    let known_age = (1..=MAX_AGE).contains(&age);
    known_age
        .then(|| state.cards(Zone::Deck(age)))
        .and_then(|mut deck| deck.find(|&c| state.identity(c).is_none()))
        .ok_or(format!("there aren't that many cards of age {age}"))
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
