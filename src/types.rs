//! The words the whole crate shares: players, colors, icons and so on.

use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

pub const MAX_PLAYERS: usize = 3;
/// How many can play.
pub(crate) const PLAYER_COUNTS: RangeInclusive<u8> = 2..=MAX_PLAYERS as u8;

/// A seat at the table. `Player(0)` is p1.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Player(pub(crate) u8);

impl Player {
    pub fn from_seat(seat: u8) -> Option<Player> {
        (1..=MAX_PLAYERS as u8)
            .contains(&seat)
            .then(|| Player(seat - 1))
    }

    /// The seat number, starting from 1.
    pub fn seat(self) -> u8 {
        self.0 + 1
    }

    /// For looking things up in a list with one item per player.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "p{}", self.seat())
    }
}

impl fmt::Debug for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}

/// Whose knowledge a log or a view is limited to. Written "full", "p1" or
/// "public".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viewer {
    /// Everything that any player has seen.
    Full,
    Seat(Player),
    /// Only what everybody at the table has seen.
    Public,
}

impl Viewer {
    /// Whether this viewer knows everything that the player knows.
    pub fn includes(self, player: Player) -> bool {
        self == Viewer::Full || self == Viewer::Seat(player)
    }
}

impl fmt::Display for Viewer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Viewer::Full => f.write_str("full"),
            Viewer::Seat(player) => write!(f, "{player}"),
            Viewer::Public => f.write_str("public"),
        }
    }
}

impl FromStr for Viewer {
    type Err = String;

    fn from_str(name: &str) -> Result<Viewer, String> {
        match name {
            "full" => return Ok(Viewer::Full),
            "public" => return Ok(Viewer::Public),
            _ => {}
        }
        let seat = name.strip_prefix('p').and_then(|n| n.parse().ok());
        let player = seat.and_then(Player::from_seat);
        player
            .map(Viewer::Seat)
            .ok_or("expected full, public or a player such as p1".into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl Color {
    pub const ALL: [Color; 5] = [
        Color::Red,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Purple,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Authority,
    Concept,
    Health,
    Industry,
    Efficiency,
    Prosperity,
    Avatar,
}

impl Icon {
    pub const ALL: [Icon; 7] = [
        Icon::Authority,
        Icon::Concept,
        Icon::Health,
        Icon::Industry,
        Icon::Efficiency,
        Icon::Prosperity,
        Icon::Avatar,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Icon::Authority => "authority",
            Icon::Concept => "concept",
            Icon::Health => "health",
            Icon::Industry => "industry",
            Icon::Efficiency => "efficiency",
            Icon::Prosperity => "prosperity",
            Icon::Avatar => "avatar",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Splay {
    Left,
    Right,
    Up,
    Aslant,
}

/// A special achievement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Special {
    Monument,
    Empire,
    World,
    Wonder,
    Universe,
}

impl Special {
    pub const ALL: [Special; 5] = [
        Special::Monument,
        Special::Empire,
        Special::World,
        Special::Wonder,
        Special::Universe,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Special::Monument => "Monument",
            Special::Empire => "Empire",
            Special::World => "World",
            Special::Wonder => "Wonder",
            Special::Universe => "Universe",
        }
    }

    pub fn from_name(name: &str) -> Option<Special> {
        Special::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// How the game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameOver {
    /// `None` if the game is a draw.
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
