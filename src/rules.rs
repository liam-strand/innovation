//! The rules around the cards: setup, turns, dogma actions and winning.

use crate::cards::{CardId, Icon, MAX_AGE};
use crate::event::{Event, Step};
use crate::fx::{Choice, Do, Flow, Fx, Opt, Purpose, Stop};
use crate::state::{Card, End, Player, Special, SpecialPlace, Splay, State, Zone};

/// One action, from the state it starts in and the answers given so far.
/// Running it again always gives the same outcome.
#[derive(Clone)]
pub(crate) struct Action {
    pub start: State,
    pub kind: ActionKind,
    pub answers: Vec<Choice>,
    pub facts: Vec<Fact>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionKind {
    Setup,
    Turn,
}

/// Something a log tells us about a card's front.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fact {
    /// We learn it once this many events have happened in the action.
    pub at: usize,
    pub card: Card,
    /// `None` means we lost track of which card it is.
    pub id: Option<CardId>,
}

#[derive(Clone)]
pub(crate) struct Outcome {
    pub state: State,
    pub events: Vec<Event>,
    /// `None` if the action was completed.
    pub stop: Option<Stop>,
}

/// How the game ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameOver {
    /// Empty if the game is a draw.
    pub winner: Option<Player>,
    pub reason: Reason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Achievements,
    Score,
    Effect,
    Elimination,
}

impl Action {
    pub fn new(start: State, kind: ActionKind) -> Action {
        Action {
            start,
            kind,
            answers: Vec::new(),
            facts: Vec::new(),
        }
    }

    pub fn run(&self) -> Outcome {
        let mut fx = Fx::new(self);
        let result = fx.learn().and_then(|()| match self.kind {
            ActionKind::Setup => setup(&mut fx),
            ActionKind::Turn => take_action(&mut fx),
        });
        Outcome {
            state: fx.state,
            events: fx.events,
            stop: result.err(),
        }
    }
}

/// Rulebook p 5.
fn setup(fx: &mut Fx) -> Flow {
    for age in 1..MAX_AGE {
        let card = fx.state.first(Zone::Deck(age)).expect("full deck");
        fx.state.move_card(card, Zone::Available, End::Back);
    }
    let players: Vec<Player> = fx.state.players().collect();
    for &p in &players {
        fx.me = p;
        fx.draw(1)?;
        fx.draw(1)?;
    }
    // They choose at the same time, so nothing moves until all have chosen.
    let mut melds = Vec::new();
    for &p in &players {
        let options = fx.state.cards(p.hand()).map(|c| Opt::sure(Choice::Card(c)));
        let options = options.collect();
        if let Choice::Card(card) = fx.ask(p, Purpose::Setup, options)? {
            melds.push((p, card));
        }
    }
    let mut titles = Vec::new();
    for (p, card) in melds {
        fx.me = p;
        fx.put(Do::Meld, card)?;
        titles.push((fx.def(card)?.name, p));
    }
    let first = titles.into_iter().min().expect("there are players").1;
    fx.state.first = first;
    fx.state.turn = first;
    fx.state.actions_left = 1;
    Ok(())
}

fn take_action(fx: &mut Fx) -> Flow {
    let me = fx.me;
    match fx.ask(me, Purpose::Action, action_options(&fx.state))? {
        Choice::Draw => draw_action(fx)?,
        Choice::Card(card) => fx.put(Do::Meld, card)?,
        Choice::Achieve(card) => fx.put(Do::Achieve, card)?,
        Choice::Dogma(card) => dogma(fx, card)?,
        other => unreachable!("{other:?} isn't an action"),
    }
    claim_specials(fx)?;
    if let Some(winner) = achievement_winner(&fx.state) {
        let reason = Reason::Achievements;
        return Err(Stop::Over(GameOver {
            winner: Some(winner),
            reason,
        }));
    }
    fx.state.actions_left -= 1;
    if fx.state.actions_left == 0 {
        next_turn(&mut fx.state);
    }
    Ok(())
}

fn action_options(state: &State) -> Vec<Opt> {
    let me = state.turn;
    let mut options = vec![Choice::Draw];
    options.extend(state.cards(me.hand()).map(Choice::Card));
    let can_achieve =
        |c: &Card| state.score(me) >= 5 * c.age() as u32 && state.highest_top(me) >= c.age();
    let available = state.cards(Zone::Available);
    options.extend(available.filter(can_achieve).map(Choice::Achieve));
    let playable = |c: &Card| state.identity(*c).is_some_and(|id| id.def().is_playable());
    options.extend(state.tops(me).filter(playable).map(Choice::Dogma));
    options.into_iter().map(Opt::sure).collect()
}

fn draw_action(fx: &mut Fx) -> Flow {
    fx.draw(fx.state.highest_top(fx.me))?;
    Ok(())
}

/// Rulebook p 10.
fn dogma(fx: &mut Fx, card: Card) -> Flow {
    let me = fx.me;
    let def = fx.def(card)?;
    let id = fx.state.identity(card).expect("just looked at it");
    // Who shares and who is vulnerable is settled before anything happens.
    let icons = |p| fx.state.icons(p, def.featured);
    let mine = icons(me);
    let (sharing, vulnerable): (Vec<_>, Vec<_>) =
        fx.state.others(me).partition(|&p| icons(p) >= mine);

    fx.emit(Event::Dogma(id))?;
    fx.demand_transferred = false;
    let mut shared = false;
    for (number, effect) in (1..).zip(def.effects) {
        let run = effect.run().expect("only playable cards are offered");
        if effect.is_demand() {
            for &p in &vulnerable {
                fx.demander = Some(me);
                fx.step(p, Step::Demand(number), run)?;
                fx.demander = None;
            }
        } else {
            for &p in &sharing {
                fx.changed = false;
                fx.step(p, Step::Normal(number), run)?;
                shared |= fx.changed;
            }
            fx.step(me, Step::Normal(number), run)?;
        }
    }
    if shared {
        fx.step(me, Step::FreeDraw, draw_action)?;
    }
    fx.emit(Event::DogmaEnd)
}

/// Rulebook p 16. The player whose turn it is comes last.
fn claim_specials(fx: &mut Fx) -> Flow {
    let turn = fx.state.turn;
    for special in Special::ALL {
        if fx.state.special(special) != SpecialPlace::Available {
            continue;
        }
        let mut order = fx.state.others(turn).chain([turn]);
        match order.find(|&p| earns(&fx.state, p, special)) {
            Some(p) if p == turn => fx.claim(special)?,
            Some(p) => fx.step(p, Step::Aside, |fx| fx.claim(special))?,
            None => {}
        }
    }
    Ok(())
}

fn earns(state: &State, p: Player, special: Special) -> bool {
    match special {
        Special::Monument => {
            let demands = |c: &Card| state.identity(*c).is_some_and(|id| id.def().has_demand());
            state.tops(p).filter(demands).count() >= 4
        }
        Special::Empire => (Icon::ALL.iter())
            .filter(|&&i| i != Icon::Avatar)
            .all(|&i| state.icons(p, i) >= 3),
        Special::World => state.icons(p, Icon::Efficiency) >= 12,
        Special::Wonder => crate::cards::Color::ALL.iter().all(|&c| {
            matches!(
                state.splay(p, c),
                Some(Splay::Right | Splay::Up | Splay::Aslant)
            )
        }),
        Special::Universe => state.tops(p).filter(|c| c.age() >= 8).count() == 5,
    }
}

/// Rulebook p 17.
pub fn achievements_to_win(players: u8) -> usize {
    8usize.saturating_sub(players as usize).max(3)
}

fn achievement_winner(state: &State) -> Option<Player> {
    let needed = achievements_to_win(state.player_count());
    let order = state.others(state.turn).chain([state.turn]);
    // On a tie, the first in turn order wins; max_by_key would pick the last.
    let mut best: Option<Player> = None;
    for p in order.filter(|&p| state.achievements(p) >= needed) {
        if best.is_none_or(|b| state.achievements(p) > state.achievements(b)) {
            best = Some(p);
        }
    }
    best
}

fn next_turn(state: &mut State) {
    let n = state.player_count();
    let seats_after_first = |p: Player| (p.0 + n - state.first.0) % n;
    let next = state.others(state.turn).next().expect("someone is left");
    if seats_after_first(next) < seats_after_first(state.turn) {
        state.round += 1;
    }
    state.turn = next;
    state.actions_left = 2;
}

/// A player gives up. The others play on, if there are at least two.
pub(crate) fn concede(state: &mut State, player: Player) -> Option<GameOver> {
    if state.turn == player {
        next_turn(state);
    }
    state.eliminate(player);
    let mut left = state.players();
    match (left.next(), left.next()) {
        (winner, None) => Some(GameOver {
            winner,
            reason: Reason::Elimination,
        }),
        _ => None,
    }
}

impl GameOver {
    /// Someone had to draw a card above age 11. The highest score wins, then
    /// the most achievements.
    pub(crate) fn by_score(state: &State) -> GameOver {
        let rank = |p: Player| (state.score(p), state.achievements(p));
        let best = state.players().map(rank).max();
        let mut leaders = state.players().filter(|&p| Some(rank(p)) == best);
        let winner = leaders.next().filter(|_| leaders.next().is_none());
        GameOver {
            winner,
            reason: Reason::Score,
        }
    }
}
