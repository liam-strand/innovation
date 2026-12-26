//! Shared by the tests that replay short logs.

use innovation::Viewer;
use innovation::replay::{Replay, replay};

/// A log that starts from a position.
pub fn from(position: &str, moves: &str) -> String {
    format!("[Position \"{position}\"]\n{moves}\n")
}

#[track_caller]
pub fn ok(log: &str) -> Replay {
    replay(log).unwrap_or_else(|e| panic!("{e}\n{log}"))
}

/// Where everything is after a log, on one line.
#[track_caller]
pub fn end(log: &str) -> String {
    one_line(&ok(log).game.position(Viewer::Full).to_string())
}

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
