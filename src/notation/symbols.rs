//! How the notation spells things. The parser and the printer share these.

use super::ast::{Set, Verb, Zone};
use crate::types::{Color, Reason, Splay};

/// Pairs each value with its spelling. None is the start of a later one.
pub type Table<T, const N: usize> = [(T, &'static str); N];

pub const VERBS: Table<Verb, 10> = [
    (Verb::Meld, "m"),
    (Verb::Tuck, "t"),
    (Verb::Score, "s"),
    (Verb::Return, "r"),
    (Verb::Reveal, "v"),
    (Verb::Foreshadow, "f"),
    (Verb::Safeguard, "g"),
    (Verb::Junk, "j"),
    (Verb::Achieve, "a"),
    (Verb::Parley, "y"),
];

pub const ZONES: Table<Zone, 11> = [
    (Zone::Hand, "hand"),
    (Zone::Score, "score"),
    (Zone::Board, "board"),
    (Zone::Achievements, "achievements"),
    (Zone::Forecast, "forecast"),
    (Zone::Safe, "safe"),
    (Zone::Display, "display"),
    (Zone::Museum, "museum"),
    (Zone::Available, "available"),
    (Zone::Junk, "junk"),
    (Zone::Deck, "deck"),
];

pub const SETS: Table<Set, 6> = [
    (Set::Artifacts, "A"),
    (Set::Base, "B"),
    (Set::Cities, "C"),
    (Set::Echoes, "E"),
    (Set::Figures, "F"),
    (Set::Unseen, "U"),
];

pub const COLORS: Table<Color, 5> = [
    (Color::Red, "R"),
    (Color::Yellow, "Y"),
    (Color::Green, "G"),
    (Color::Blue, "B"),
    (Color::Purple, "P"),
];

pub const SPLAYS: Table<Splay, 4> = [
    (Splay::Left, "<"),
    (Splay::Right, ">"),
    (Splay::Up, "^"),
    (Splay::Aslant, "/"),
];

pub const REASONS: Table<Reason, 4> = [
    (Reason::Achievements, "achievements"),
    (Reason::Score, "score"),
    (Reason::Effect, "effect"),
    (Reason::Elimination, "elimination"),
];

pub fn spelling<T: PartialEq>(table: &[(T, &'static str)], value: T) -> &'static str {
    let entry = table.iter().find(|(v, _)| *v == value);
    entry.expect("tables are complete").1
}
