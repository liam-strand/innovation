//! The syntax tree of `innovation-notation.ebnf`, one type per rule or so.
//!
//! It covers the whole notation, including the expansions the engine doesn't
//! know yet. Printing a tree gives it back in a tidy layout.

use crate::cards::Color;
use crate::state::Splay;

/// Where in the text something was written, for error messages. All positions
/// are equal, so trees compare by content.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pos(pub usize);

impl PartialEq for Pos {
    fn eq(&self, _: &Pos) -> bool {
        true
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Document {
    Record(Record),
    Position(Position),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Record {
    pub tags: Vec<Tag>,
    pub setup: Vec<Initial>,
    pub entries: Vec<Entry>,
    pub result: Option<GameResult>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    pub name: String,
    pub value: String,
}

/// p1 m B012 (B010)
#[derive(Clone, Debug, PartialEq)]
pub struct Initial {
    pub player: Seat,
    pub meld: CardCode,
    pub hand: Option<CardCode>,
    pub pos: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Turn(Turn),
    Concede(Seat, Pos),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub round: u32,
    pub player: Seat,
    pub free: Option<Free>,
    pub actions: Vec<Action>,
    pub pos: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Free {
    pub dogma: Option<Dogma>,
    pub triggered: Option<Vec<Effect>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub kind: ActionKind,
    pub triggered: Option<Vec<Effect>>,
    pub pos: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ActionKind {
    Draw(Draw),
    /// A draw that karma replaced by something else.
    ReplacedDraw,
    Meld(CardCode, Option<Source>),
    Achieve(Item),
    Dogma(Dogma),
    Decree(String),
    Ext(Ext),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dogma {
    pub card: CardCode,
    pub modifiers: Vec<Modifier>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Modifier {
    Parley(Item),
    Endorse(CardCode, Item),
    Auspice,
    Triggered(Vec<Effect>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub label: Option<Label>,
    pub kind: BlockKind,
    pub player: Seat,
    pub effects: Vec<Effect>,
    pub pos: Pos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Effect(u8),
    Echo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Normal,
    Demand,
    FreeDraw,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    pub kind: EffectKind,
    pub pos: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EffectKind {
    Draw(Draw),
    Dig(Draw),
    /// Something done to each of some cards.
    Cards(Verb, Vec<Item>),
    Transfer(Vec<Item>, Place),
    /// Mine, then theirs.
    Exchange(Vec<Item>, Vec<Item>),
    JunkDeck(Back),
    Seize(CardCode),
    Splay {
        board: Option<Seat>,
        color: Color,
        /// `None` to unsplay.
        splay: Option<Splay>,
    },
    Coin(bool),
    Choose(Vec<Choice>),
    Decline,
    Dogma(Dogma),
    Promote(Dogma),
    Aside(Seat, Vec<Effect>),
    Ext(Ext),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Meld,
    Tuck,
    Score,
    Return,
    Reveal,
    Foreshadow,
    Safeguard,
    Junk,
    /// Takes a single card.
    Achieve,
    /// Takes a single card.
    Parley,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub back: Back,
    pub identity: Option<CardCode>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Card(CardCode),
    Color(Color),
    Player(Seat),
    Icon(String),
    Number(u32),
    Set(Set),
    Yes,
    No,
}

/// ~keyword(items)
#[derive(Clone, Debug, PartialEq)]
pub struct Ext {
    pub keyword: String,
    pub items: Option<Vec<Item>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub thing: Thing,
    pub source: Option<Source>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    Card(CardCode),
    Hidden(Back),
    Special(String),
    Unknown,
}

/// @score:2
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub place: Place,
    pub nth: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub player: Option<Seat>,
    pub zone: Option<Zone>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Hand,
    Score,
    Board,
    Achievements,
    Forecast,
    Safe,
    Display,
    Museum,
    Available,
    Junk,
    Deck,
}

impl Zone {
    pub const ALL: [(Zone, &str); 11] = [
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
}

/// The back of a card: its age, and its set if it isn't from the base set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Back {
    pub set: Option<Set>,
    pub age: u8,
}

/// B001
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardCode {
    pub set: Set,
    pub number: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Artifacts,
    Base,
    Cities,
    Echoes,
    Figures,
    Unseen,
}

/// A seat number, 1 to 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat(pub u8);

#[derive(Clone, Debug, PartialEq)]
pub struct GameResult {
    /// Empty for a draw.
    pub winners: Vec<Seat>,
    pub reason: Option<Reason>,
    pub pos: Pos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Achievements,
    Score,
    Effect,
    Elimination,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    pub round: u32,
    pub to_move: Seat,
    pub actions_left: Option<u8>,
    pub players: Vec<PlayerState>,
    pub shared: Vec<Contents>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerState {
    pub player: Seat,
    pub piles: Vec<Pile>,
    pub contents: Vec<Contents>,
}

/// Top card first.
#[derive(Clone, Debug, PartialEq)]
pub struct Pile {
    pub color: Color,
    pub splay: Option<Splay>,
    pub cards: Vec<CardCode>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Contents {
    pub zone: Zone,
    pub things: Vec<Thing>,
}
