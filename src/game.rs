//! A game in progress, one decision at a time.

use crate::event::Event;
use crate::fx::{Choice, Decision, Stop};
use crate::rng::Rng;
use crate::rules::{Action, ActionKind, Fact, GameOver, Outcome, Reason, concede};
use crate::state::{MAX_PLAYERS, Player, State, Viewer};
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

/// A finished part of the game.
pub enum Happened {
    Setup(Vec<Event>),
    Action {
        round: u32,
        player: Player,
        /// Without any, the player tried to draw above age 11.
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
        assert!(
            (2..=MAX_PLAYERS as u8).contains(&players),
            "only 2 or 3 players are supported"
        );
        Game::begin(
            State::shuffled(players, &mut Rng::new(seed)),
            ActionKind::Setup,
        )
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
        let mut game = self.clone();
        game.answer(choice)?;
        if game.now.stop.is_none() {
            game.next_action();
        }
        Ok(game)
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
    pub fn with_history<T>(&self, mut read: impl FnMut(&Happened) -> T) -> Vec<T> {
        let mut past = Vec::new();
        let mut next = &self.past;
        while let Some(node) = next {
            past.push(&node.what);
            next = &node.before;
        }
        let mut seen: Vec<T> = past.into_iter().rev().map(&mut read).collect();
        let failed_draw = self.result().is_some_and(|r| r.reason == Reason::Score);
        if !self.events().is_empty() || failed_draw {
            seen.push(read(&self.current()));
        }
        seen
    }

    fn current(&self) -> Happened {
        let events = self.now.events.clone();
        match self.action.kind {
            ActionKind::Setup => Happened::Setup(events),
            ActionKind::Turn => Happened::Action {
                round: self.action.start.round,
                player: self.action.start.turn,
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
    pub(crate) fn answer(&mut self, choice: Choice) -> Result<(), IllegalMove> {
        if self.decision().is_none() {
            return Err(IllegalMove("there is nothing to choose".into()));
        }
        self.action.answers.push(choice);
        self.rerun()
    }

    pub(crate) fn learn(&mut self, fact: Fact) -> Result<(), IllegalMove> {
        self.action.facts.push(fact);
        self.rerun()
    }

    fn rerun(&mut self) -> Result<(), IllegalMove> {
        self.now = self.action.run();
        match &self.now.stop {
            Some(Stop::Illegal(why)) => Err(IllegalMove(why.clone())),
            _ => Ok(()),
        }
    }

    pub(crate) fn next_action(&mut self) {
        debug_assert!(self.now.stop.is_none());
        self.remember(self.current());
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
