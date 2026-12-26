//! A game in progress, one decision at a time.

use crate::decision::{Choice, Decision};
use crate::event::Event;
use crate::fx::{Fact, Stop};
use crate::rng::Rng;
use crate::rules::{Action, ActionKind, Outcome, concede};
use crate::state::State;
use crate::types::{GameOver, Player, Viewer};
use std::sync::Arc;

/// A game at some point in time. Playing gives a new game and leaves the old
/// one as it was. Copies share their history, so they are cheap.
///
/// A `Game` knows everything. To see only what a player may, use
/// [`Game::view`].
#[derive(Clone)]
pub struct Game {
    /// Where the game began, unless it began with the setup.
    start: Option<Arc<State>>,
    past: Option<Arc<Past>>,
    action: Action,
    now: Outcome,
}

struct Past {
    before: Option<Arc<Past>>,
    what: Happened,
}

/// A part of the game.
#[derive(Clone, Debug)]
pub enum Happened {
    Setup(Vec<Event>),
    Action {
        round: u32,
        player: Player,
        events: Vec<Event>,
    },
    Concession(Player),
}

/// A move that the rules don't allow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IllegalMove(pub String);

impl std::fmt::Display for IllegalMove {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for IllegalMove {}

impl Game {
    /// Shuffles and deals. The same seed always gives the same deal. Panics
    /// unless there are 2 or 3 players.
    pub fn new(players: u8, seed: u64) -> Game {
        let start = State::shuffled(players, &mut Rng::new(seed));
        Game::begin(start, ActionKind::Setup)
    }

    pub(crate) fn begin(start: State, kind: ActionKind) -> Game {
        let action = Action::new(start, kind);
        let now = action.run();
        Game {
            start: (kind == ActionKind::Turn).then(|| Arc::new(start)),
            past: None,
            action,
            now,
        }
    }

    pub fn state(&self) -> &State {
        &self.now.state
    }

    /// The position the game began from, unless it began with the setup.
    pub(crate) fn start_position(&self, viewer: Viewer) -> Option<String> {
        self.start.as_ref().map(|start| {
            Game::begin(**start, ActionKind::Turn)
                .position(viewer)
                .to_string()
        })
    }

    /// The choice to be made now, or `None` if the game is over.
    pub fn decision(&self) -> Option<&Decision> {
        match &self.now.stop {
            Some(Stop::Decide(decision)) => Some(decision),
            _ => None,
        }
    }

    pub fn result(&self) -> Option<&GameOver> {
        match &self.now.stop {
            Some(Stop::Over(result)) => Some(result),
            _ => None,
        }
    }

    pub fn play(&self, choice: Choice) -> Result<Game, IllegalMove> {
        let mut game = self.answer(choice)?;
        while let Some(decision) = game.decision()
            && decision.any_order
        {
            game = game.answer(decision.options[0].choice)?;
        }
        if game.now.stop.is_none() {
            game.next_action();
        }
        Ok(game)
    }

    /// Plays the option with this index, in the order of the decision's list.
    pub fn play_option(&self, index: usize) -> Result<Game, IllegalMove> {
        match self.decision().and_then(|d| d.options.get(index)) {
            Some(option) => self.play(option.choice),
            None => Err(IllegalMove(format!("there is no option {index}"))),
        }
    }

    /// A player gives up. If there are at least two others, they play on.
    /// Only possible between actions.
    pub fn concede(&self, player: Player) -> Result<Game, IllegalMove> {
        let illegal = |why: &str| Err(IllegalMove(format!("{player} can't concede: {why}")));
        if self.result().is_some() {
            return illegal("the game is over");
        }
        if self.action.kind == ActionKind::Setup || !self.events().is_empty() {
            return illegal("an action is going on");
        }
        if !self.state().players().any(|p| p == player) {
            return illegal("they aren't playing");
        }
        let mut state = *self.state();
        let over = concede(&mut state, player);
        let mut game = self.clone();
        game.remember(Happened::Concession(player));
        game.action = Action::new(state, ActionKind::Turn);
        game.now = match over {
            Some(over) => Outcome {
                state,
                events: Vec::new(),
                stop: Some(Stop::Over(over)),
            },
            None => game.action.run(),
        };
        Ok(game)
    }

    /// Everything that happened, oldest first. An action that isn't finished
    /// is missing its end.
    pub fn history(&self) -> Vec<Happened> {
        let past = std::iter::successors(self.past.as_ref(), |p| p.before.as_ref());
        let mut history: Vec<Happened> = past.map(|p| p.what.clone()).collect();
        history.reverse();
        if !self.events().is_empty() {
            history.push(self.happened(self.events().to_vec()));
        }
        history
    }

    /// The current action, given its events.
    fn happened(&self, events: Vec<Event>) -> Happened {
        match self.action.kind {
            ActionKind::Setup => Happened::Setup(events),
            ActionKind::Turn => Happened::Action {
                round: self.action.start.round(),
                player: self.action.start.turn(),
                events,
            },
        }
    }

    fn remember(&mut self, what: Happened) {
        self.past = Some(Arc::new(Past {
            before: self.past.take(),
            what,
        }));
    }

    // ---- For replaying, where actions are finished by hand ----

    /// What has happened in the current action.
    pub(crate) fn events(&self) -> &[Event] {
        &self.now.events
    }

    pub(crate) fn stop(&self) -> Option<&Stop> {
        self.now.stop.as_ref()
    }

    /// Makes a choice, but doesn't go on to the next action.
    pub(crate) fn answer(&self, choice: Choice) -> Result<Game, IllegalMove> {
        if self.decision().is_none() {
            return Err(IllegalMove("there is nothing to choose".into()));
        }
        let mut action = self.action.clone();
        action.answers.push(choice);
        self.with_action(action)
    }

    pub(crate) fn learn(&self, fact: Fact) -> Result<Game, IllegalMove> {
        let mut action = self.action.clone();
        action.facts.push(fact);
        self.with_action(action)
    }

    /// The same game, but with this as the current action.
    fn with_action(&self, action: Action) -> Result<Game, IllegalMove> {
        let now = action.run();
        if let Some(Stop::Illegal(why)) = now.stop {
            return Err(IllegalMove(why));
        }
        Ok(Game {
            start: self.start.clone(),
            past: self.past.clone(),
            action,
            now,
        })
    }

    pub(crate) fn next_action(&mut self) {
        debug_assert!(self.now.stop.is_none());
        let events = std::mem::take(&mut self.now.events);
        self.remember(self.happened(events));
        self.action = Action::new(self.now.state, ActionKind::Turn);
        self.now = self.action.run();
    }
}

impl Drop for Past {
    /// Unlinks a long history in a loop, rather than by deep recursion.
    fn drop(&mut self) {
        let mut next = self.before.take();
        while let Some(node) = next {
            match Arc::try_unwrap(node) {
                Ok(mut past) => next = past.before.take(),
                Err(_) => break,
            }
        }
    }
}
