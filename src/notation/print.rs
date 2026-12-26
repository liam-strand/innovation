//! Turns syntax trees back into text.

use super::ast::*;
use crate::cards::Color;
use crate::state::Splay;
use std::fmt::{self, Display, Formatter, Result, Write};

/// Writes things with a separator in between.
fn list<T: Display>(f: &mut Formatter, items: &[T], separator: &str) -> Result {
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            f.write_str(separator)?;
        }
        write!(f, "{item}")?;
    }
    Ok(())
}

fn braces(f: &mut Formatter, effects: &[Effect]) -> Result {
    f.write_char('{')?;
    list(f, effects, "; ")?;
    f.write_char('}')
}

impl Display for Document {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Document::Record(r) => write!(f, "{r}"),
            Document::Position(p) => write!(f, "{p}"),
        }
    }
}

impl Display for Record {
    fn fmt(&self, f: &mut Formatter) -> Result {
        for tag in &self.tags {
            writeln!(f, "[{} \"{}\"]", tag.name, tag.value)?;
        }
        if !self.setup.is_empty() {
            f.write_str("0. ")?;
            list(f, &self.setup, ", ")?;
            f.write_char('\n')?;
        }
        for entry in &self.entries {
            writeln!(f, "{entry}")?;
        }
        match &self.result {
            Some(result) => writeln!(f, "{result}"),
            None => Ok(()),
        }
    }
}

impl Display for Initial {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{} m {}", self.player, self.meld)?;
        match self.hand {
            Some(card) => write!(f, " ({card})"),
            None => Ok(()),
        }
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Entry::Turn(turn) => write!(f, "{turn}"),
            Entry::Concede(player, _) => write!(f, "{player} concedes"),
        }
    }
}

impl Display for Turn {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}.{} ", self.round, self.player)?;
        if let Some(free) = &self.free {
            f.write_char('+')?;
            if let Some(dogma) = &free.dogma {
                write!(f, "x {dogma}")?;
                triggered(f, &free.triggered)?;
            } else {
                braces(f, free.triggered.as_deref().unwrap_or_default())?;
            }
            f.write_str(" | ")?;
        }
        list(f, &self.actions, " | ")
    }
}

fn triggered(f: &mut Formatter, effects: &Option<Vec<Effect>>) -> Result {
    if let Some(effects) = effects {
        f.write_char(' ')?;
        braces(f, effects)?;
    }
    Ok(())
}

impl Display for Action {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match &self.kind {
            ActionKind::Draw(draw) => write!(f, "d{draw}")?,
            ActionKind::ReplacedDraw => f.write_char('d')?,
            ActionKind::Meld(card, None) => write!(f, "m {card}")?,
            ActionKind::Meld(card, Some(source)) => write!(f, "m {card}{source}")?,
            ActionKind::Achieve(item) => write!(f, "a {item}")?,
            ActionKind::Dogma(dogma) => write!(f, "x {dogma}")?,
            ActionKind::Decree(name) => write!(f, "i *{name}")?,
            ActionKind::Ext(ext) => write!(f, "{ext}")?,
        }
        triggered(f, &self.triggered)
    }
}

impl Display for Dogma {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}", self.card)?;
        if !self.modifiers.is_empty() {
            f.write_str(" (")?;
            list(f, &self.modifiers, "; ")?;
            f.write_char(')')?;
        }
        for block in &self.blocks {
            write!(f, " {block}")?;
        }
        Ok(())
    }
}

impl Display for Modifier {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Modifier::Parley(item) => write!(f, "y {item}"),
            Modifier::Endorse(city, item) => write!(f, "e {city} {item}"),
            Modifier::Auspice => f.write_char('h'),
            Modifier::Triggered(effects) => braces(f, effects),
        }
    }
}

impl Display for Block {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self.label {
            Some(Label::Effect(n)) => write!(f, "{n}:")?,
            Some(Label::Echo) => f.write_str("e:")?,
            None => {}
        }
        f.write_str(match self.kind {
            BlockKind::Normal => "",
            BlockKind::Demand => "!",
            BlockKind::FreeDraw => "+",
        })?;
        write!(f, "{}", self.player)?;
        braces(f, &self.effects)
    }
}

impl Display for Effect {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match &self.kind {
            EffectKind::Draw(draw) => write!(f, "d{draw}"),
            EffectKind::Dig(draw) => write!(f, "u {draw}"),
            EffectKind::Cards(verb, items) => {
                write!(f, "{} ", verb.letter())?;
                list(f, items, ",")
            }
            EffectKind::Transfer(items, place) => {
                f.write_str("> ")?;
                list(f, items, ",")?;
                write!(f, " {place}")
            }
            EffectKind::Exchange(mine, theirs) => {
                f.write_str("w ")?;
                list(f, mine, ",")?;
                f.write_str(if mine.is_empty() { "<>" } else { " <>" })?;
                if !theirs.is_empty() {
                    f.write_char(' ')?;
                    list(f, theirs, ",")?;
                }
                Ok(())
            }
            EffectKind::JunkDeck(back) => write!(f, "j deck {back}"),
            EffectKind::Seize(card) => write!(f, "z {card}"),
            EffectKind::Splay {
                board,
                color,
                splay,
            } => {
                f.write_char('k')?;
                if let Some(player) = board {
                    write!(f, "{player}.")?;
                }
                let sign = splay.map_or('_', splay_sign);
                write!(f, "{}{sign}", color_letter(*color))
            }
            EffectKind::Coin(won) => f.write_str(if *won { "n win" } else { "n lose" }),
            EffectKind::Choose(choices) => {
                f.write_str("c ")?;
                list(f, choices, ",")
            }
            EffectKind::Decline => f.write_char('-'),
            EffectKind::Dogma(dogma) => write!(f, "x {dogma}"),
            EffectKind::Promote(dogma) => write!(f, "o {dogma}"),
            EffectKind::Aside(player, effects) => {
                write!(f, "{player}")?;
                braces(f, effects)
            }
            EffectKind::Ext(ext) => write!(f, "{ext}"),
        }
    }
}

impl Display for Draw {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}", self.back)?;
        match self.identity {
            Some(card) => write!(f, "={card}"),
            None => Ok(()),
        }
    }
}

impl Display for Choice {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Choice::Card(card) => write!(f, "{card}"),
            Choice::Color(color) => f.write_char(color_letter(*color)),
            Choice::Player(player) => write!(f, "{player}"),
            Choice::Icon(icon) => write!(f, ":{icon}"),
            Choice::Number(n) => write!(f, "{n}"),
            Choice::Set(set) => write!(f, "set {set}"),
            Choice::Yes => f.write_str("yes"),
            Choice::No => f.write_str("no"),
        }
    }
}

impl Display for Ext {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "~{}", self.keyword)?;
        if let Some(items) = &self.items {
            f.write_char('(')?;
            list(f, items, ",")?;
            f.write_char(')')?;
        }
        Ok(())
    }
}

impl Display for Item {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}", self.thing)?;
        match &self.source {
            Some(source) => write!(f, "{source}"),
            None => Ok(()),
        }
    }
}

impl Display for Thing {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Thing::Card(card) => write!(f, "{card}"),
            Thing::Hidden(back) => write!(f, "{back}"),
            Thing::Special(name) => write!(f, "*{name}"),
            Thing::Unknown => f.write_char('?'),
        }
    }
}

impl Display for Source {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "@{}", self.place)?;
        match self.nth {
            Some(n) => write!(f, ":{n}"),
            None => Ok(()),
        }
    }
}

impl Display for Place {
    fn fmt(&self, f: &mut Formatter) -> Result {
        if let Some(player) = self.player {
            write!(f, "{player}")?;
        }
        if self.player.is_some() && self.zone.is_some() {
            f.write_char('.')?;
        }
        match self.zone {
            Some(zone) => write!(f, "{zone}"),
            None => Ok(()),
        }
    }
}

impl Display for Zone {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let name = Zone::ALL.iter().find(|(z, _)| z == self).unwrap().1;
        f.write_str(name)
    }
}

impl Display for Back {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self.set {
            Some(set) => write!(f, "{set}{}", self.age),
            None => write!(f, "{}", self.age),
        }
    }
}

impl Display for CardCode {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}{:03}", self.set, self.number)
    }
}

impl Display for Set {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_char(match self {
            Set::Artifacts => 'A',
            Set::Base => 'B',
            Set::Cities => 'C',
            Set::Echoes => 'E',
            Set::Figures => 'F',
            Set::Unseen => 'U',
        })
    }
}

impl Display for Seat {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "p{}", self.0)
    }
}

impl Display for GameResult {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_str("# ")?;
        match self.winners[..] {
            [] => f.write_str("draw")?,
            _ => list(f, &self.winners, ",")?,
        }
        match self.reason {
            Some(reason) => write!(f, " ({reason})"),
            None => Ok(()),
        }
    }
}

impl Display for Reason {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_str(match self {
            Reason::Achievements => "achievements",
            Reason::Score => "score",
            Reason::Effect => "effect",
            Reason::Elimination => "elimination",
        })
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}.{}", self.round, self.to_move)?;
        if let Some(n) = self.actions_left {
            write!(f, "/{n}")?;
        }
        for player in &self.players {
            write!(f, "\n  {} [", player.player)?;
            list(f, &player.piles, " ")?;
            f.write_char(']')?;
            for contents in &player.contents {
                write!(f, " {contents}")?;
            }
        }
        if !self.shared.is_empty() {
            f.write_str("\n  shared ")?;
            list(f, &self.shared, " ")?;
        }
        Ok(())
    }
}

impl Display for Pile {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_char(color_letter(self.color))?;
        if let Some(splay) = self.splay {
            f.write_char(splay_sign(splay))?;
        }
        f.write_char(':')?;
        list(f, &self.cards, ",")
    }
}

impl Display for Contents {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}(", self.zone)?;
        list(f, &self.things, ",")?;
        f.write_char(')')
    }
}

impl Verb {
    pub fn letter(self) -> char {
        match self {
            Verb::Meld => 'm',
            Verb::Tuck => 't',
            Verb::Score => 's',
            Verb::Return => 'r',
            Verb::Reveal => 'v',
            Verb::Foreshadow => 'f',
            Verb::Safeguard => 'g',
            Verb::Junk => 'j',
            Verb::Achieve => 'a',
            Verb::Parley => 'y',
        }
    }
}

fn color_letter(color: Color) -> char {
    match color {
        Color::Red => 'R',
        Color::Yellow => 'Y',
        Color::Green => 'G',
        Color::Blue => 'B',
        Color::Purple => 'P',
    }
}

fn splay_sign(splay: Splay) -> char {
    match splay {
        Splay::Left => '<',
        Splay::Right => '>',
        Splay::Up => '^',
        Splay::Aslant => '/',
    }
}
