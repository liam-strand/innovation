//! Replays a written record, checking every step against the rules.
//!
//! The engine runs the game. Whenever it needs a decision, the replayer looks
//! at what the log says next; and whatever the engine says happened has to be
//! what the log says happened.
//!
//! A log can leave out what its writer couldn't see. Cards then stay
//! unidentified until the log shows them, and choices that can't be fully
//! checked are listed in [`Replay::unverified`].

mod action;
mod log;

use crate::convert::{ONLY_2_OR_3, ONLY_BASE, card_id, player};
use crate::decision::Choice;
use crate::fx::Fact;
use crate::game::Game;
use crate::notation::ast::{self, Document, Entry, Pos};
use crate::notation::{self, line_column};
use crate::record;
use crate::rules::ActionKind;
use crate::state::State;
use crate::types::{PLAYER_COUNTS, Viewer};
use std::fmt;

/// A replayed game.
pub struct Replay {
    /// Where the log ends.
    pub game: Game,
    /// The game just before each action, in order.
    pub before: Vec<Game>,
    /// Choices that may have been illegal, for all the log tells us.
    pub unverified: Vec<Note>,
    /// Whose view of the game the log is.
    pub viewer: Viewer,
}

/// Something to say about a place in the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub line: usize,
    pub column: usize,
    /// Such as "3.p2, action 1".
    pub during: String,
    pub message: String,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: ", self.line, self.column)?;
        if !self.during.is_empty() {
            write!(f, "{}: ", self.during)?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Note {}

/// What's wrong, and where.
type Problem = (Pos, String);
type Checked<T = ()> = Result<T, Problem>;

/// Turns an error into a [`Problem`] at this place.
fn at<E: ToString>(pos: Pos) -> impl Fn(E) -> Problem {
    move |e| (pos, e.to_string())
}

/// Replays a record, stopping at the first thing the rules don't allow.
pub fn replay(text: &str) -> Result<Replay, Note> {
    let document = notation::parse(text).map_err(|e| Note {
        line: e.line,
        column: e.column,
        during: String::new(),
        message: e.message,
    })?;
    let note = |(pos, message): Problem, during: &str| {
        let (line, column) = line_column(text, pos.0);
        Note {
            line,
            column,
            during: during.into(),
            message,
        }
    };
    let Document::Record(record) = document else {
        let why = "this is a position, not a game record";
        return Err(note((Pos(0), why.into()), ""));
    };

    let viewer = check_tags(&record).map_err(|e| note(e, ""))?;
    let mut game = if record.setup.is_empty() {
        start_from_position(&record).map_err(|e| note(e, ""))?
    } else {
        replay_setup(&record.setup, viewer).map_err(|e| note(e, "0."))?
    };
    let mut before = Vec::new();
    let mut unverified = Vec::new();
    for entry in &record.entries {
        match entry {
            Entry::Concede(who, pos) => {
                let after = player(*who)
                    .map_err(at(*pos))
                    .and_then(|p| game.concede(p).map_err(at(*pos)));
                game = after.map_err(|e| note(e, &format!("{who} concedes")))?;
            }
            Entry::Turn(turn) => {
                let label = format!("{}.{}", turn.round, turn.player);
                if turn.free.is_some() {
                    let why = "free actions need the Artifacts expansion";
                    return Err(note((turn.pos, why.into()), &label));
                }
                for (action, number) in turn.actions.iter().zip(1..) {
                    let during = format!("{label}, action {number}");
                    let (after, doubts) = check_turn(&game, turn, action.pos)
                        .and_then(|()| action::replay_action(&game, action, viewer))
                        .map_err(|e| note(e, &during))?;
                    unverified.extend(doubts.into_iter().map(|d| note(d, &during)));
                    before.push(game);
                    game = after;
                }
            }
        }
    }
    if let Some(result) = &record.result {
        game = check_result(game, result).map_err(|e| note(e, ""))?;
    }
    Ok(Replay {
        game,
        before,
        unverified,
        viewer,
    })
}

fn tag<'a>(record: &'a ast::Record, name: &str) -> Option<&'a str> {
    let tag = record.tags.iter().find(|t| t.name == name);
    tag.map(|t| t.value.as_str())
}

/// Finds out whose log it is, and whether we can handle it.
fn check_tags(record: &ast::Record) -> Checked<Viewer> {
    let start = Pos(0);
    let viewer = tag(record, "View").unwrap_or("public");
    let viewer = viewer.parse().map_err(|_| {
        let why = "expected \"full\", \"public\" or a player";
        (start, format!("[View \"{viewer}\"]: {why}"))
    })?;
    if tag(record, "Sets").is_some_and(|sets| sets != "Base") {
        return Err((start, ONLY_BASE.into()));
    }
    if let (Some(_), [first, ..]) = (tag(record, "Position"), &record.setup[..]) {
        let why = "a game from a Position has no starting melds";
        return Err((first.pos, why.into()));
    }
    Ok(viewer)
}

fn start_from_position(record: &ast::Record) -> Checked<Game> {
    let start = Pos(0);
    let Some(text) = tag(record, "Position") else {
        let why = "the record has to begin with the starting melds (0. p1 m ...) \
                   or a Position tag";
        return Err((start, why.into()));
    };
    let game = match notation::parse(text) {
        Ok(Document::Position(position)) => Game::from_position(&position),
        Ok(Document::Record(_)) => Err("this isn't a position".into()),
        Err(e) => Err(e.message),
    };
    game.map_err(|e| (start, format!("in the Position tag: {e}")))
}

fn replay_setup(setup: &[ast::Initial], viewer: Viewer) -> Checked<Game> {
    let n = setup.len() as u8;
    let last = setup.last().expect("not empty");
    if !PLAYER_COUNTS.contains(&n) {
        return Err((last.pos, ONLY_2_OR_3.into()));
    }
    let mut game = Game::begin(State::new(n), ActionKind::Setup);
    for (initial, number) in setup.iter().zip(1..) {
        let pos = initial.pos;
        if initial.player.0 != number {
            let why = format!("expected p{number}: list players in seat order");
            return Err((pos, why));
        }
        let who = player(initial.player).map_err(at(pos))?;
        if initial.hand.is_none() && viewer.includes(who) {
            let why = "the log has to give the card kept in hand: p1 m B012 (B007)";
            return Err((pos, why.into()));
        }
        let drawn: Vec<_> = game.state().cards(who.hand()).collect();
        for (&card, code) in drawn.iter().zip([Some(initial.meld), initial.hand]) {
            if let Some(code) = code {
                let id = Some(card_id(code).map_err(at(pos))?);
                game = game.learn(Fact { at: 0, card, id }).map_err(at(pos))?;
            }
        }
        game = game.answer(Choice::Card(drawn[0])).map_err(at(pos))?;
    }
    game.next_action();
    Ok(game)
}

fn check_turn(game: &Game, turn: &ast::Turn, pos: Pos) -> Checked {
    if game.result().is_some() {
        return Err((pos, "the game is already over".into()));
    }
    let state = game.state();
    if state.turn().seat() == turn.player.0 && state.round() == turn.round {
        return Ok(());
    }
    let left = match state.actions_left() {
        1 => "1 action",
        _ => "2 actions",
    };
    let (round, player) = (state.round(), state.turn());
    Err((pos, format!("it's {round}.{player}, with {left} left")))
}

/// Compares the result with the actual one. Returns the finished game.
fn check_result(mut game: Game, written: &ast::GameResult) -> Checked<Game> {
    let pos = written.pos;
    // The draw that ends a game has no card to write down.
    if game.result().is_none()
        && let Ok(after) = game.play(Choice::Draw)
        && after.result().is_some()
    {
        game = after;
    }
    let Some(over) = game.result() else {
        return Err((pos, "by the rules, the game isn't over yet".into()));
    };
    let actual = record::result(over);
    let same_reason = written.reason.is_none() || written.reason == actual.reason;
    if written.winners != actual.winners || !same_reason {
        return Err((pos, format!("by the rules, the result is {actual}")));
    }
    Ok(game)
}
