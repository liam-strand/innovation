//! A recursive descent parser: one method per grammar rule.
//!
//! `tests/grammar.rs` checks that it accepts exactly what the grammar does.

use super::ast::*;
use super::symbols::{COLORS, REASONS, SETS, SPLAYS, VERBS, ZONES};
use crate::types::{Color, Splay};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for ParseError {}

/// The line and column of a byte offset, both counting from 1.
pub fn line_column(text: &str, at: usize) -> (usize, usize) {
    let before = &text[..at.min(text.len())];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    (
        before.matches('\n').count() + 1,
        before[line_start..].chars().count() + 1,
    )
}

pub fn parse(text: &str) -> Result<Document, ParseError> {
    let as_record = whole(text, Parser::record).map(Document::Record);
    let failed = match as_record {
        Ok(document) => return Ok(document),
        Err(failed) => failed,
    };
    let failed = match whole(text, Parser::position) {
        Ok(position) => return Ok(Document::Position(position)),
        // Report on whichever reading got further.
        Err(other) if other.0 > failed.0 => other,
        Err(_) => failed,
    };
    let (line, column) = line_column(text, failed.0);
    let rest = text[failed.0..].trim_start();
    let message = match rest.split_whitespace().next() {
        Some(next) if failed.1.is_empty() => format!("didn't expect \"{next}\" here"),
        Some(next) => format!("expected {}, found \"{next}\"", failed.1),
        None => format!("expected {}, but the text ends here", failed.1),
    };
    Err(ParseError {
        line,
        column,
        message,
    })
}

/// Where parsing failed, and what was expected there. That's empty if the text
/// could have ended there.
type Failed = (usize, &'static str);
type Parsed<T> = Result<T, Failed>;

fn whole<'a, T>(text: &'a str, rule: impl Fn(&mut Parser<'a>) -> Parsed<T>) -> Parsed<T> {
    let mut p = Parser { text, at: 0 };
    p.space();
    let value = rule(&mut p)?;
    p.space();
    match p.at == text.len() {
        true => Ok(value),
        false => p.fail(""),
    }
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    // ---- Characters ----

    fn fail<T>(&self, expected: &'static str) -> Parsed<T> {
        Err((self.at, expected))
    }

    fn peek(&self) -> u8 {
        self.peek_at(0)
    }

    fn peek_at(&self, offset: usize) -> u8 {
        let byte = self.text.as_bytes().get(self.at + offset);
        byte.copied().unwrap_or(0)
    }

    fn pos(&self) -> Pos {
        Pos(self.at)
    }

    fn eat(&mut self, token: &str) -> bool {
        let found = self.text[self.at..].starts_with(token);
        if found {
            self.at += token.len();
        }
        found
    }

    fn expect(&mut self, token: &str, expected: &'static str) -> Parsed<()> {
        match self.eat(token) {
            true => Ok(()),
            false => self.fail(expected),
        }
    }

    /// Skips whitespace and comments. Says whether there were any.
    fn space(&mut self) -> bool {
        let start = self.at;
        loop {
            match self.peek() {
                b' ' | b'\t' | b'\r' | b'\n' => self.at += 1,
                b'%' => match self.text[self.at..].find(['\r', '\n']) {
                    Some(end) => self.at += end + 1,
                    None => break,
                },
                _ => break,
            }
        }
        self.at > start
    }

    fn need_space(&mut self) -> Parsed<()> {
        match self.space() {
            true => Ok(()),
            false => self.fail("a space"),
        }
    }

    fn while_(&mut self, test: impl Fn(u8) -> bool) -> &str {
        let start = self.at;
        while self.peek() != 0 && test(self.peek()) {
            self.at += 1;
        }
        &self.text[start..self.at]
    }

    /// Tries a rule; if it fails, goes back to where it started.
    fn attempt<T>(&mut self, rule: impl FnOnce(&mut Self) -> Parsed<T>) -> Option<T> {
        let start = self.at;
        let result = rule(self).ok();
        if result.is_none() {
            self.at = start;
        }
        result
    }

    /// Eats whichever of these comes next.
    fn one_of<T: Copy>(
        &mut self,
        table: &[(T, &'static str)],
        expected: &'static str,
    ) -> Parsed<T> {
        match table.iter().find(|(_, spelling)| self.eat(spelling)) {
            Some(&(value, _)) => Ok(value),
            None => self.fail(expected),
        }
    }

    /// At least one character that passes the test.
    fn word(&mut self, test: impl Fn(u8) -> bool, expected: &'static str) -> Parsed<String> {
        let word = self.while_(test).to_string();
        match word.is_empty() {
            true => self.fail(expected),
            false => Ok(word),
        }
    }

    /// Skips optional space, but only if what comes after it passes the test.
    /// Says whether it did.
    fn space_before(&mut self, test: impl Fn(&Self) -> bool) -> bool {
        let start = self.at;
        self.space();
        let found = test(self);
        if !found {
            self.at = start;
        }
        found
    }

    /// `S? token`, or nothing at all.
    fn space_then(&mut self, token: &str) -> bool {
        self.space_before(|p| p.text[p.at..].starts_with(token)) && self.eat(token)
    }

    /// `rule ( S? separator S? rule )*`
    fn list<T>(
        &mut self,
        separator: &str,
        mut rule: impl FnMut(&mut Self) -> Parsed<T>,
    ) -> Parsed<Vec<T>> {
        let mut items = vec![rule(self)?];
        while self.space_then(separator) {
            self.space();
            items.push(rule(self)?);
        }
        Ok(items)
    }

    // ---- Game record ----

    fn record(&mut self) -> Parsed<Record> {
        let mut record = Record::default();
        while self.peek() == b'[' {
            record.tags.push(self.tag()?);
            self.space();
        }
        if self.eat("0.") {
            self.space();
            record.setup = self.list(",", Self::initial)?;
            self.need_space()?;
        }
        record.entries.push(Entry::Turn(self.turn()?));
        loop {
            let end = self.at;
            if !self.space() {
                return Ok(record);
            }
            match self.peek() {
                b'1'..=b'9' => record.entries.push(Entry::Turn(self.turn()?)),
                b'p' => {
                    let pos = self.pos();
                    let player = self.player()?;
                    self.need_space()?;
                    self.expect("concedes", "\"concedes\"")?;
                    record.entries.push(Entry::Concede(player, pos));
                }
                b'#' => {
                    record.result = Some(self.result()?);
                    return Ok(record);
                }
                _ => {
                    self.at = end;
                    return Ok(record);
                }
            }
        }
    }

    fn tag(&mut self) -> Parsed<Tag> {
        self.expect("[", "a tag")?;
        let name = self.word(|c| c.is_ascii_alphabetic(), "a tag name")?;
        self.need_space()?;
        self.expect("\"", "a quoted value")?;
        let Some(end) = self.text[self.at..].find('"') else {
            return self.fail("a closing quote");
        };
        let value = self.text[self.at..self.at + end].to_string();
        self.at += end + 1;
        self.expect("]", "\"]\"")?;
        Ok(Tag { name, value })
    }

    fn initial(&mut self) -> Parsed<Initial> {
        let pos = self.pos();
        let player = self.player()?;
        self.need_space()?;
        self.expect("m", "the starting meld")?;
        self.space();
        let meld = self.card()?;
        let mut hand = None;
        if self.space_then("(") {
            self.space();
            hand = Some(self.card()?);
            self.space();
            self.expect(")", "\")\"")?;
        }
        Ok(Initial {
            player,
            meld,
            hand,
            pos,
        })
    }

    fn round(&mut self) -> Parsed<u32> {
        let start = self.at;
        if !matches!(self.peek(), b'1'..=b'9') {
            return self.fail("a turn such as 1.p1");
        }
        let digits = self.while_(|c| c.is_ascii_digit());
        digits.parse().or(Err((start, "a smaller round number")))
    }

    fn turn(&mut self) -> Parsed<Turn> {
        let pos = self.pos();
        let round = self.round()?;
        self.expect(".", "\".\"")?;
        self.space();
        let player = self.player()?;
        self.need_space()?;
        let mut free = None;
        if self.eat("+") {
            self.space();
            free = Some(self.free()?);
            self.space();
            self.expect("|", "\"|\"")?;
            self.space();
        }
        Ok(Turn {
            round,
            player,
            free,
            actions: self.list("|", Self::action)?,
            pos,
        })
    }

    fn free(&mut self) -> Parsed<Free> {
        if self.eat("x") {
            self.space();
            return Ok(Free {
                dogma: Some(self.execution()?),
                triggered: self.maybe_triggered()?,
            });
        }
        Ok(Free {
            dogma: None,
            triggered: Some(self.triggered()?),
        })
    }

    fn action(&mut self) -> Parsed<Action> {
        let pos = self.pos();
        let kind = self.action_kind()?;
        Ok(Action {
            kind,
            triggered: self.maybe_triggered()?,
            pos,
        })
    }

    fn action_kind(&mut self) -> Parsed<ActionKind> {
        if self.eat("~") {
            return self.ext().map(ActionKind::Ext);
        }
        let letter = self.peek();
        if !b"dmaxi".contains(&letter) {
            return self.fail("an action");
        }
        self.at += 1;
        self.space();
        Ok(match letter {
            b'd' if self.peek() == b'{' => ActionKind::ReplacedDraw,
            b'd' => ActionKind::Draw(self.draw()?),
            b'm' => ActionKind::Meld(Item {
                thing: Thing::Card(self.card()?),
                source: self.source()?,
            }),
            b'a' => ActionKind::Achieve(self.item()?),
            b'x' => ActionKind::Dogma(self.execution()?),
            _ => ActionKind::Decree(self.special()?),
        })
    }

    fn triggered(&mut self) -> Parsed<Vec<Effect>> {
        self.expect("{", "\"{\"")?;
        self.space();
        if self.eat("}") {
            return Ok(Vec::new());
        }
        let effects = self.list(";", Self::effect)?;
        self.space();
        self.expect("}", "\";\" or \"}\"")?;
        Ok(effects)
    }

    fn maybe_triggered(&mut self) -> Parsed<Option<Vec<Effect>>> {
        match self.space_before(|p| p.peek() == b'{') {
            true => self.triggered().map(Some),
            false => Ok(None),
        }
    }

    // ---- Dogma ----

    /// Everything after the `x` or `o`.
    fn execution(&mut self) -> Parsed<Dogma> {
        let mut dogma = Dogma {
            card: self.card()?,
            modifiers: Vec::new(),
            blocks: Vec::new(),
        };
        if self.space_then("(") {
            self.space();
            dogma.modifiers = self.list(";", Self::modifier)?;
            self.space();
            self.expect(")", "\";\" or \")\"")?;
        }
        while self.space_before(Self::at_block) {
            dogma.blocks.push(self.block()?);
        }
        Ok(dogma)
    }

    fn modifier(&mut self) -> Parsed<Modifier> {
        match self.peek() {
            b'{' => Ok(Modifier::Triggered(self.triggered()?)),
            b'h' => {
                self.at += 1;
                Ok(Modifier::Auspice)
            }
            b'y' => {
                self.at += 1;
                self.space();
                Ok(Modifier::Parley(self.item()?))
            }
            b'e' => {
                self.at += 1;
                self.space();
                let city = self.card()?;
                self.need_space()?;
                Ok(Modifier::Endorse(city, self.item()?))
            }
            _ => self.fail("a dogma modifier"),
        }
    }

    /// Tells `1:p1{` and `p1{` from a new turn or `p1 concedes`.
    fn at_block(&self) -> bool {
        match self.peek() {
            b'!' | b'+' => true,
            b'1'..=b'9' | b'e' => self.peek_at(1) == b':',
            b'p' => {
                let rest = &self.text[self.at + 1..];
                rest.trim_start_matches(|c: char| c.is_ascii_digit())
                    .starts_with('{')
            }
            _ => false,
        }
    }

    fn block(&mut self) -> Parsed<Block> {
        let pos = self.pos();
        let label = match (self.peek(), self.peek_at(1)) {
            (b'e', b':') => Some(Label::Echo),
            (n @ b'1'..=b'9', b':') => Some(Label::Effect(n - b'0')),
            _ => None,
        };
        if label.is_some() {
            self.at += 2;
        }
        let kind = match self.peek() {
            b'!' => BlockKind::Demand,
            b'+' => BlockKind::FreeDraw,
            _ => BlockKind::Normal,
        };
        if kind != BlockKind::Normal {
            self.at += 1;
        }
        Ok(Block {
            label,
            kind,
            player: self.player()?,
            effects: self.triggered()?,
            pos,
        })
    }

    fn effect(&mut self) -> Parsed<Effect> {
        let pos = self.pos();
        let kind = self.effect_kind()?;
        Ok(Effect { kind, pos })
    }

    fn effect_kind(&mut self) -> Parsed<EffectKind> {
        if self.peek() == b'p' {
            return Ok(EffectKind::Aside(self.player()?, self.triggered()?));
        }
        if self.eat("-") {
            return Ok(EffectKind::Decline);
        }
        if self.eat("~") {
            return self.ext().map(EffectKind::Ext);
        }
        if let Ok(verb) = self.one_of(&VERBS, "") {
            self.space();
            return self.cards(verb);
        }
        let letter = self.peek();
        if !b"duz>wkcnxo".contains(&letter) {
            return self.fail("an effect");
        }
        self.at += 1;
        self.space();
        Ok(match letter {
            b'd' => EffectKind::Draw(self.draw()?),
            b'u' => EffectKind::Dig(self.draw()?),
            b'z' => EffectKind::Seize(self.card()?),
            b'>' => {
                let items = self.items()?;
                self.need_space()?;
                EffectKind::Transfer(items, self.place()?)
            }
            b'w' => {
                let mut mine = Vec::new();
                if self.peek() != b'<' {
                    mine = self.items()?;
                    self.space();
                }
                self.expect("<>", "\"<>\"")?;
                let theirs = self.attempt(|p| {
                    p.space();
                    p.items()
                });
                EffectKind::Exchange(mine, theirs.unwrap_or_default())
            }
            b'k' => self.splay_pile()?,
            b'c' => EffectKind::Choose(self.list(",", Self::choice)?),
            b'n' if self.eat("win") => EffectKind::Coin(true),
            b'n' if self.eat("lose") => EffectKind::Coin(false),
            b'n' => return self.fail("\"win\" or \"lose\""),
            b'x' => EffectKind::Dogma(self.execution()?),
            _ => EffectKind::Promote(self.execution()?),
        })
    }

    /// The part after the verb.
    fn cards(&mut self, verb: Verb) -> Parsed<EffectKind> {
        if verb == Verb::Junk && self.eat("deck") {
            self.space();
            return self.back().map(EffectKind::JunkDeck);
        }
        let items = match verb {
            Verb::Achieve | Verb::Parley => vec![self.item()?],
            _ => self.items()?,
        };
        Ok(EffectKind::Cards(verb, items))
    }

    fn draw(&mut self) -> Parsed<Draw> {
        let back = self.back()?;
        let identity = match self.eat("=") {
            true => Some(self.card()?),
            false => None,
        };
        Ok(Draw { back, identity })
    }

    fn splay_pile(&mut self) -> Parsed<EffectKind> {
        let mut board = None;
        if self.peek() == b'p' {
            board = Some(self.player()?);
            self.expect(".", "\".\"")?;
        }
        let color = self.color()?;
        let splay = self.splay();
        if splay.is_none() {
            self.expect("_", "a splay: < > ^ / or _")?;
        }
        Ok(EffectKind::Splay {
            board,
            color,
            splay,
        })
    }

    fn choice(&mut self) -> Parsed<Choice> {
        if self.eat("yes") {
            return Ok(Choice::Yes);
        }
        if self.eat("no") {
            return Ok(Choice::No);
        }
        if self.eat("set") {
            self.need_space()?;
            return self.set().map(Choice::Set);
        }
        match self.peek() {
            b':' => {
                self.at += 1;
                let name = self.word(|c| c.is_ascii_lowercase(), "an icon name")?;
                Ok(Choice::Icon(name))
            }
            b'0'..=b'9' => Ok(Choice::Number(self.number()?)),
            b'p' => self.player().map(Choice::Player),
            _ => match self.attempt(Self::card) {
                Some(card) => Ok(Choice::Card(card)),
                None => match self.color() {
                    Ok(color) => Ok(Choice::Color(color)),
                    Err(_) => self.fail("a choice"),
                },
            },
        }
    }

    /// The part after the `~`.
    fn ext(&mut self) -> Parsed<Ext> {
        let keyword = self.word(|c| c.is_ascii_lowercase(), "a keyword")?;
        let mut items = None;
        if self.eat("(") {
            self.space();
            items = Some(match self.peek() {
                b')' => Vec::new(),
                _ => self.items()?,
            });
            self.space();
            self.expect(")", "\")\"")?;
        }
        Ok(Ext { keyword, items })
    }

    // ---- Cards and places ----

    fn items(&mut self) -> Parsed<Vec<Item>> {
        self.list(",", Self::item)
    }

    fn item(&mut self) -> Parsed<Item> {
        Ok(Item {
            thing: self.thing()?,
            source: self.source()?,
        })
    }

    fn thing(&mut self) -> Parsed<Thing> {
        match self.peek() {
            b'?' => {
                self.at += 1;
                Ok(Thing::Unknown)
            }
            b'*' => self.special().map(Thing::Special),
            _ => match self.attempt(Self::card) {
                Some(card) => Ok(Thing::Card(card)),
                None => match self.back() {
                    Ok(back) => Ok(Thing::Hidden(back)),
                    Err(_) => self.fail("a card"),
                },
            },
        }
    }

    fn source(&mut self) -> Parsed<Option<Source>> {
        if !self.eat("@") {
            return Ok(None);
        }
        let place = self.place()?;
        let nth = match self.eat(":") {
            true => Some(self.number()?),
            false => None,
        };
        Ok(Some(Source { place, nth }))
    }

    fn place(&mut self) -> Parsed<Place> {
        if self.peek() != b'p' {
            let zone = Some(self.zone()?);
            return Ok(Place { player: None, zone });
        }
        let player = Some(self.player()?);
        let zone = match self.eat(".") {
            true => Some(self.zone()?),
            false => None,
        };
        Ok(Place { player, zone })
    }

    fn zone(&mut self) -> Parsed<Zone> {
        self.one_of(&ZONES, "a place such as hand or p2.score")
    }

    fn back(&mut self) -> Parsed<Back> {
        let set = self.set().ok();
        let two = &self.text.as_bytes()[self.at..];
        let (age, length) = match two {
            [b'1', b'0', ..] => (10, 2),
            [b'1', b'1', ..] => (11, 2),
            [n @ b'0'..=b'9', ..] => (n - b'0', 1),
            _ => return self.fail("an age from 0 to 11"),
        };
        self.at += length;
        Ok(Back { set, age })
    }

    fn card(&mut self) -> Parsed<CardCode> {
        let start = self.at;
        let expected = "a card such as B001";
        let set = self.set().or(Err((start, expected)))?;
        let mut number = 0;
        for _ in 0..3 {
            let digit = self.peek();
            if !digit.is_ascii_digit() {
                return Err((start, expected));
            }
            number = number * 10 + (digit - b'0') as u16;
            self.at += 1;
        }
        Ok(CardCode { set, number })
    }

    fn set(&mut self) -> Parsed<Set> {
        self.one_of(&SETS, "a set: A, B, C, E, F or U")
    }

    fn special(&mut self) -> Parsed<String> {
        self.expect("*", "a name such as *World")?;
        self.word(|c| c.is_ascii_alphabetic(), "a name")
    }

    fn player(&mut self) -> Parsed<Seat> {
        let expected = "a player from p1 to p10";
        if self.peek() != b'p' {
            return self.fail(expected);
        }
        let (seat, length) = match (self.peek_at(1), self.peek_at(2)) {
            (b'1', b'0') => (10, 3),
            (n @ b'1'..=b'9', _) => (n - b'0', 2),
            _ => return self.fail(expected),
        };
        self.at += length;
        Ok(Seat(seat))
    }

    fn color(&mut self) -> Parsed<Color> {
        self.one_of(&COLORS, "a color: R, Y, G, B or P")
    }

    fn splay(&mut self) -> Option<Splay> {
        self.one_of(&SPLAYS, "a splay").ok()
    }

    fn number(&mut self) -> Parsed<u32> {
        let start = self.at;
        let digits = self.while_(|c| c.is_ascii_digit());
        digits.parse().or(Err((start, "a number")))
    }

    // ---- Result and position ----

    fn result(&mut self) -> Parsed<GameResult> {
        let pos = self.pos();
        self.expect("#", "a result")?;
        self.space();
        let mut winners = Vec::new();
        if !self.eat("draw") {
            winners = self.list(",", Self::player)?;
        }
        let mut reason = None;
        if self.space_then("(") {
            reason = Some(self.one_of(&REASONS, "a reason")?);
            self.expect(")", "\")\"")?;
        }
        Ok(GameResult {
            winners,
            reason,
            pos,
        })
    }

    fn position(&mut self) -> Parsed<Position> {
        let round = self.round()?;
        self.expect(".", "\".\"")?;
        let to_move = self.player()?;
        let mut actions_left = None;
        if self.eat("/") {
            actions_left = match self.peek() {
                n @ b'1'..=b'2' => Some(n - b'0'),
                _ => return self.fail("1 or 2 actions left"),
            };
            self.at += 1;
        }
        self.need_space()?;
        let mut players = vec![self.player_state()?];
        let mut shared = Vec::new();
        loop {
            let end = self.at;
            let spaced = self.space();
            if spaced && self.peek() == b'p' {
                players.push(self.player_state()?);
            } else if spaced && self.eat("shared") {
                self.need_space()?;
                shared.push(self.contents()?);
                while let Some(contents) = self.attempt(|p| {
                    p.need_space()?;
                    p.contents()
                }) {
                    shared.push(contents);
                }
                break;
            } else {
                self.at = end;
                break;
            }
        }
        Ok(Position {
            round,
            to_move,
            actions_left,
            players,
            shared,
        })
    }

    fn player_state(&mut self) -> Parsed<PlayerState> {
        let player = self.player()?;
        self.space();
        self.expect("[", "a board in [ ]")?;
        self.space();
        let mut piles = Vec::new();
        while !self.eat("]") {
            piles.push(self.pile()?);
            if !self.space() && self.peek() != b']' {
                return self.fail("a space or \"]\"");
            }
        }
        let mut contents = Vec::new();
        while let Some(zone) = self.attempt(|p| {
            p.space();
            p.contents()
        }) {
            contents.push(zone);
        }
        Ok(PlayerState {
            player,
            piles,
            contents,
        })
    }

    fn pile(&mut self) -> Parsed<Pile> {
        let color = self.color()?;
        let splay = self.splay();
        self.expect(":", "\":\"")?;
        let mut cards = vec![self.card()?];
        while self.eat(",") {
            cards.push(self.card()?);
        }
        Ok(Pile {
            color,
            splay,
            cards,
        })
    }

    fn contents(&mut self) -> Parsed<Contents> {
        let zone = self.zone()?;
        self.space();
        self.expect("(", "\"(\"")?;
        self.space();
        let things = self.list(",", Self::thing)?;
        self.space();
        self.expect(")", "\")\"")?;
        Ok(Contents { zone, things })
    }
}
