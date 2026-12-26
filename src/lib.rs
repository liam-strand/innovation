//! A rules engine for Innovation Ultimate.
//!
//! - [`game::Game`] plays by the rules, one decision at a time.
//! - [`view::View`] is what a single player can see of a game.
//! - [`replay::replay`] checks and replays a written record.
//! - [`bot::Bot`] is anything that plays by looking at views.

pub mod bot;
pub mod cards;
pub mod event;
pub mod fx;
pub mod game;
pub mod notation;
pub mod position;
pub mod record;
pub mod replay;
pub mod rng;
pub mod rules;
pub mod state;
pub mod view;
