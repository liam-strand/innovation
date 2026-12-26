//! The rules around the cards: setup, turns, dogma actions and winning.

use crate::cards::{MAX_AGE, Run};
use crate::decision::{Choice, Opt, Purpose};
use crate::event::{Do, Event, Step};
use crate::fx::{Fact, Flow, Fx, Stop};
use crate::state::{Card, End, SpecialPlace, State, Zone};
use crate::types::{Color, GameOver, Icon, Player, Reason, Special, Splay};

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

#[derive(Clone)]
pub(crate) struct Outcome {
    pub state: State,
    pub events: Vec<Event>,
    /// `None` if the action was completed.
    pub stop: Option<Stop>,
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
        let mut fx = Fx::new(self.start, &self.answers, &self.facts);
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
        return Err(Stop::Over(GameOver {
            winner: Some(winner),
            reason: Reason::Achievements,
        }));
    }
    fx.state.actions_left -= 1;
    if fx.state.actions_left == 0 || fx.state.has_lost(me) {
        next_turn(&mut fx.state);
    }
    Ok(())
}

fn action_options(state: &State) -> Vec<Opt> {
    let me = state.turn;
    let highest = (state.score(me) / 5).min(state.highest_top(me) as u32);
    let achievable = |c: &Card| c.age() as u32 <= highest;
    let playable = |&c: &Card| state.board_identity(c).def().is_playable();
    let available = state.cards(Zone::Available);
    std::iter::once(Choice::Draw)
        .chain(state.cards(me.hand()).map(Choice::Card))
        .chain(available.filter(achievable).map(Choice::Achieve))
        .chain(state.tops(me).filter(playable).map(Choice::Dogma))
        .map(Opt::sure)
        .collect()
}

fn draw_action(fx: &mut Fx) -> Flow {
    fx.draw(fx.state.highest_top(fx.me))?;
    Ok(())
}

/// Rulebook p 10.
fn dogma(fx: &mut Fx, card: Card) -> Flow {
    let me = fx.me;
    let id = fx.state.board_identity(card);
    let def = id.def();
    // Who shares and who is vulnerable is settled before anything happens.
    let icons = |p| fx.state.icons(p, def.featured);
    let mine = icons(me);
    let (sharing, vulnerable): (Vec<_>, Vec<_>) =
        fx.state.others(me).partition(|&p| icons(p) >= mine);

    // Carries out one effect. Says whether it changed anything.
    let run = |fx: &mut Fx, player, step, run: Run| {
        let before = fx.events.len();
        // Someone who loses stops there, but the others carry on.
        fx.catch(Stop::Lost, |fx| fx.step(player, step, run))?;
        Ok(fx.events[before..].iter().any(Event::is_change))
    };
    fx.catch(Stop::DogmaComplete, |fx| {
        fx.begin_dogma(id)?;
        let mut shared = false;
        for (number, effect) in (1..).zip(def.effects) {
            let body = effect.run().expect("only playable cards are offered");
            if effect.is_demand() {
                for &p in &vulnerable {
                    run(fx, p, Step::Demand(number), body)?;
                }
            } else {
                for &p in &sharing {
                    shared |= run(fx, p, Step::Normal(number), body)?;
                }
                run(fx, me, Step::Normal(number), body)?;
            }
        }
        if shared && !fx.state.has_lost(me) {
            run(fx, me, Step::FreeDraw, draw_action)?;
        }
        fx.close()
    })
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
            let demands = |&c: &Card| state.board_identity(c).def().has_demand();
            state.tops(p).filter(demands).count() >= 4
        }
        Special::Empire => {
            let counts = state.icon_counts(p);
            let mut needed = Icon::ALL.into_iter().filter(|&i| i != Icon::Avatar);
            needed.all(|i| counts[i as usize] >= 3)
        }
        Special::World => state.icons(p, Icon::Efficiency) >= 12,
        Special::Wonder => Color::ALL.into_iter().all(|c| {
            let splay = state.splay(p, c);
            splay.is_some_and(|s| s != Splay::Left)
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
    state.last_one_left()
}
