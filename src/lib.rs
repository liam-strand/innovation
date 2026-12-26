//! A rules engine for Innovation Ultimate.
//!
//! - [`Game`] plays by the rules, one decision at a time.
//! - [`View`] is what a single player can see of a game.
//! - [`replay::replay`] checks and replays a written record.
//! - [`bot::Bot`] is anything that plays by looking at views.

pub mod bot;
pub mod cards;
pub mod decision;
pub mod event;
pub mod game;
pub mod notation;
pub mod replay;
pub mod rng;
pub mod state;
pub mod view;

mod convert;
mod fx;
mod position;
mod record;
mod rules;
mod types;

pub use game::{Game, IllegalMove};
pub use rules::achievements_to_win;
pub use types::{Color, GameOver, Icon, MAX_PLAYERS, Player, Reason, Special, Splay, Viewer};
pub use view::View;
