//! Reads what a log says about one action, step by step.

use super::Checked;
use crate::convert::block_header;
use crate::event::Step;
use crate::notation::ast::{self, Block, Effect, EffectKind, Item, Pos, Verb};
use crate::types::Player;
use std::fmt;

/// Something the log says happened, down to a single card.
#[derive(Clone, Copy)]
pub enum Said<'a> {
    Draw(&'a ast::Draw),
    Card(Verb, &'a Item),
    Transfer(&'a Item, ast::Place),
    /// The two halves of an exchange.
    Give(&'a Item),
    Take(&'a Item),
    Dogma(&'a ast::Dogma),
    Aside(ast::Seat, &'a [Effect]),
    Other(&'a EffectKind),
}

impl fmt::Display for Said<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Said::Draw(draw) => write!(f, "d{draw}"),
            Said::Card(verb, item) => write!(f, "{verb} {item}"),
            Said::Transfer(item, place) => write!(f, "> {item} {place}"),
            Said::Give(item) => write!(f, "w {item} <>"),
            Said::Take(item) => write!(f, "w <> {item}"),
            Said::Dogma(dogma) => write!(f, "x {}", dogma.card),
            Said::Aside(player, _) => write!(f, "{player}{{...}}"),
            Said::Other(kind) => write!(f, "{kind}"),
        }
    }
}

enum Frame<'a> {
    /// The action itself.
    Action(Said<'a>, Pos),
    /// Effects that are still to come.
    Effects {
        rest: &'a [Effect],
        /// Which item of the first effect we're at.
        item: usize,
        /// The last effect before these, or else whatever they're part of.
        before: Pos,
    },
    /// The blocks of a dogma that are still to come.
    Blocks(&'a [Block], Pos),
}

/// A place in the log. What the log says is nested, so this is a stack.
pub struct Log<'a> {
    /// Innermost last.
    frames: Vec<Frame<'a>>,
}

impl<'a> Log<'a> {
    pub fn new(action: &'a ast::Action) -> Log<'a> {
        let mut log = Log { frames: Vec::new() };
        log.open(action.triggered.as_deref().unwrap_or_default(), action.pos);
        let said = match &action.kind {
            ast::ActionKind::Draw(draw) => Said::Draw(draw),
            ast::ActionKind::Meld(item) => Said::Card(Verb::Meld, item),
            ast::ActionKind::Achieve(item) => Said::Card(Verb::Achieve, item),
            ast::ActionKind::Dogma(dogma) => Said::Dogma(dogma),
            // Refused when it comes to choosing the action.
            _ => return log,
        };
        log.frames.push(Frame::Action(said, action.pos));
        log
    }

    /// What the log says next, if anything.
    pub fn peek(&self) -> Option<Said<'a>> {
        match *self.frames.last()? {
            Frame::Action(said, _) => Some(said),
            Frame::Blocks(..) => None,
            Frame::Effects { rest, item, .. } => Some(match &rest.first()?.kind {
                EffectKind::Draw(draw) => Said::Draw(draw),
                EffectKind::Cards(verb, items) => Said::Card(*verb, &items[item]),
                EffectKind::Transfer(items, place) => Said::Transfer(&items[item], *place),
                EffectKind::Exchange(mine, _) if item < mine.len() => Said::Give(&mine[item]),
                EffectKind::Exchange(mine, theirs) if !(mine.is_empty() && theirs.is_empty()) => {
                    Said::Take(&theirs[item - mine.len()])
                }
                EffectKind::Dogma(dogma) => Said::Dogma(dogma),
                EffectKind::Aside(player, effects) => Said::Aside(*player, effects),
                other => Said::Other(other),
            }),
        }
    }

    /// Moves on from what [`Log::peek`] returned.
    pub fn next(&mut self) {
        match self.frames.last_mut() {
            Some(Frame::Action(..)) => {
                self.frames.pop();
            }
            Some(Frame::Effects { rest, item, before }) => {
                let effect = &rest[0];
                let count = match &effect.kind {
                    EffectKind::Cards(_, items) | EffectKind::Transfer(items, _) => items.len(),
                    EffectKind::Exchange(mine, theirs) => mine.len() + theirs.len(),
                    _ => 1,
                };
                *item += 1;
                if *item == count {
                    (*rest, *item, *before) = (&rest[1..], 0, effect.pos);
                }
            }
            Some(Frame::Blocks(..)) | None => unreachable!("nothing was said"),
        }
    }

    /// Where to point if something is wrong here.
    pub fn pos(&self) -> Pos {
        match self.frames.last() {
            Some(Frame::Action(_, pos)) => *pos,
            Some(Frame::Effects { rest, before, .. }) => rest.first().map_or(*before, |e| e.pos),
            Some(Frame::Blocks(rest, dogma)) => rest.first().map_or(*dogma, |b| b.pos),
            None => Pos(0),
        }
    }

    /// Goes into some effects, which are part of whatever is at `pos`.
    pub fn open(&mut self, effects: &'a [Effect], pos: Pos) {
        self.frames.push(Frame::Effects {
            rest: effects,
            item: 0,
            before: pos,
        });
    }

    pub fn open_dogma(&mut self, dogma: &'a ast::Dogma, pos: Pos) {
        self.frames.push(Frame::Blocks(&dogma.blocks, pos));
    }

    /// Goes into the next block of a dogma if it's for this step. The log can
    /// leave out blocks in which nothing happens.
    pub fn open_block(&mut self, player: Player, step: Step) {
        let Some(Frame::Blocks(blocks, dogma)) = self.frames.last_mut() else {
            unreachable!("steps are part of a dogma");
        };
        let (kind, label) = block_header(step);
        let is_it = |b: &Block| {
            b.kind == kind && (b.label.is_none() || b.label == label) && b.player.0 == player.seat()
        };
        let (effects, pos): (&[Effect], Pos) = match *blocks {
            [block, rest @ ..] if is_it(block) => {
                *blocks = rest;
                (&block.effects, block.pos)
            }
            _ => (&[], *dogma),
        };
        self.open(effects, pos);
    }

    /// Leaves the innermost effects or blocks, which must have been read
    /// completely.
    pub fn close(&mut self) -> Checked {
        if let Some(Frame::Blocks([block, ..], _)) = self.frames.last() {
            let header = block.header();
            let why = format!("nobody carries out {header} at this point");
            return Err((block.pos, why));
        }
        if let Some(said) = self.peek() {
            let why = format!("nothing more happens here, not \"{said}\"");
            return Err((self.pos(), why));
        }
        self.frames.pop();
        Ok(())
    }

    /// Checks that the whole action has been read.
    pub fn finish(&mut self) -> Checked {
        while !self.frames.is_empty() {
            self.close()?;
        }
        Ok(())
    }
}
