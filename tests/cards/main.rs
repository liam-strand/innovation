//! What each card does, worked out by hand from its printed text.

#[path = "../common/mod.rs"]
mod common;

mod age01;
mod age02;
mod age03;
mod age04;
mod age05;
mod age06;
mod age07;
mod age08;
mod age09;
mod age10;
mod age11;

use common::{end, from, one_line};

/// Plays some moves from a position and compares where everything ends up.
#[track_caller]
fn check(position: &str, moves: &str, expected: &str) {
    let log = from(position, moves);
    assert_eq!(end(&log), one_line(expected), "\n{log}");
}
