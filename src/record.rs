//! Writes a game down in the notation.

use crate::event::{Event, Shown, Step};
use crate::fx::{self, Do};
use crate::game::{Game, Happened};
use crate::notation::ast::*;
use crate::position::{code, hidden, seat};
use crate::rules;
use crate::state::{Player, Viewer};

impl Game {
    /// The game so far, as this viewer could have written it down.
    pub fn record(&self, viewer: Viewer) -> Record {
        let mut record = Record::default();
        let tag = |name: &str, value: String| Tag {
            name: name.into(),
            value,
        };
        let label = match viewer {
            Viewer::Full => "full".into(),
            Viewer::Seat(p) => p.to_string(),
            Viewer::Public => "public".into(),
        };
        record.tags.push(tag("View", label));
        if let Some(text) = self.start_position(viewer) {
            let words: Vec<&str> = text.split_whitespace().collect();
            record.tags.push(tag("Position", words.join(" ")));
        }
        self.with_history(|what| match what {
            Happened::Setup(events) => record.setup = setup(events, viewer),
            Happened::Concession(p) => {
                record
                    .entries
                    .push(Entry::Concede(seat(*p), Pos::default()));
            }
            Happened::Action { events, .. } if events.is_empty() => {}
            Happened::Action {
                round,
                player,
                events,
            } => {
                let action = action(events, viewer);
                match record.entries.last_mut() {
                    Some(Entry::Turn(t)) if t.round == *round && t.player == seat(*player) => {
                        t.actions.push(action);
                    }
                    _ => record.entries.push(Entry::Turn(Turn {
                        round: *round,
                        player: seat(*player),
                        free: None,
                        actions: vec![action],
                        pos: Pos::default(),
                    })),
                }
            }
        });
        record.result = self.result().map(|over| GameResult {
            winners: over.winner.map(seat).into_iter().collect(),
            reason: Some(reason(over.reason)),
            pos: Pos::default(),
        });
        record
    }
}

pub(crate) fn reason(reason: rules::Reason) -> Reason {
    match reason {
        rules::Reason::Achievements => Reason::Achievements,
        rules::Reason::Score => Reason::Score,
        rules::Reason::Effect => Reason::Effect,
        rules::Reason::Elimination => Reason::Elimination,
    }
}

fn setup(events: &[Event], viewer: Viewer) -> Vec<Initial> {
    let drawn = events.iter().filter_map(|e| match e {
        Event::Draw(card) => Some(card),
        _ => None,
    });
    let drawn: Vec<&Shown> = drawn.collect();
    let melds = events.iter().filter_map(|e| match e {
        Event::Move { card, .. } => Some(card),
        _ => None,
    });
    // Each player drew two cards, in seat order.
    (melds.zip(drawn.chunks(2)).zip(1..))
        .map(|((meld, pair), number)| {
            let kept = pair.iter().find(|c| c.card != meld.card);
            Initial {
                player: Seat(number),
                meld: code(meld.id.expect("melded cards are known")),
                hand: kept.and_then(|c| seen_id(c, viewer)),
                pos: Pos::default(),
            }
        })
        .collect()
}

fn action(events: &[Event], viewer: Viewer) -> Action {
    let mut rest = events[1..].iter();
    let kind = match &events[0] {
        Event::Draw(card) => ActionKind::Draw(draw(card, viewer)),
        Event::Move { how, card, .. } => match how {
            Do::Meld => ActionKind::Meld(code(card.id.expect("melded cards are known")), None),
            _ => ActionKind::Achieve(item(card, viewer)),
        },
        Event::Dogma(id) => ActionKind::Dogma(Dogma {
            card: code(*id),
            modifiers: Vec::new(),
            blocks: blocks(&mut rest, viewer),
        }),
        other => unreachable!("{other:?} doesn't start an action"),
    };
    let after = effects(&mut rest, viewer);
    Action {
        kind,
        triggered: (!after.is_empty()).then_some(after),
        pos: Pos::default(),
    }
}

type Events<'a, 'b> = &'a mut std::slice::Iter<'b, Event>;

/// Reads up to the end of a dogma. Blocks in which nothing happened are left
/// out; the labels make clear what's missing.
fn blocks(events: Events, viewer: Viewer) -> Vec<Block> {
    let mut blocks = Vec::new();
    while let Some(Event::Begin(player, step)) = events.next() {
        let (kind, label) = block_header(*step);
        let effects = effects(events, viewer);
        if !effects.is_empty() {
            blocks.push(Block {
                label,
                kind,
                player: seat(*player),
                effects,
                pos: Pos::default(),
            });
        }
    }
    blocks
}

pub(crate) fn block_header(step: Step) -> (BlockKind, Option<Label>) {
    match step {
        Step::Normal(n) => (BlockKind::Normal, Some(Label::Effect(n))),
        Step::Demand(n) => (BlockKind::Demand, Some(Label::Effect(n))),
        Step::FreeDraw => (BlockKind::FreeDraw, None),
        Step::Aside => unreachable!("an aside isn't a block"),
    }
}

/// Reads up to the end of a step.
fn effects(events: Events, viewer: Viewer) -> Vec<Effect> {
    let mut effects: Vec<Effect> = Vec::new();
    while let Some(event) = events.next() {
        let kind = match event {
            Event::End => break,
            Event::Decline(seen) if !seen.by(viewer) => continue,
            Event::Begin(player, _) => {
                let inside = self::effects(events, viewer);
                EffectKind::Aside(seat(*player), inside)
            }
            Event::Dogma(id) => EffectKind::Dogma(Dogma {
                card: code(*id),
                modifiers: Vec::new(),
                blocks: blocks(events, viewer),
            }),
            event => simple(event, viewer).expect("the rest are simple"),
        };
        // Several cards in a row share a verb: r B001,B002.
        if let Some(last) = effects.last_mut() {
            match (&mut last.kind, &kind) {
                (EffectKind::Cards(a, items), EffectKind::Cards(b, more))
                    if a == b && *a != Verb::Achieve =>
                {
                    items.extend(more.clone());
                    continue;
                }
                (EffectKind::Transfer(items, a), EffectKind::Transfer(more, b)) if a == b => {
                    items.extend(more.clone());
                    continue;
                }
                _ => {}
            }
        }
        effects.push(Effect {
            kind,
            pos: Pos::default(),
        });
    }
    effects
}

/// How to write an event that doesn't contain others.
pub(crate) fn simple(event: &Event, viewer: Viewer) -> Option<EffectKind> {
    Some(match event {
        Event::Draw(card) => EffectKind::Draw(draw(card, viewer)),
        Event::Reveal(card) => EffectKind::Cards(Verb::Reveal, vec![item(card, viewer)]),
        Event::Move { how, card, .. } => {
            let items = vec![item(card, viewer)];
            match verb(*how) {
                Ok(verb) => EffectKind::Cards(verb, items),
                Err(place) => EffectKind::Transfer(items, place),
            }
        }
        Event::Splay(color, splay) => EffectKind::Splay {
            board: None,
            color: *color,
            splay: Some(*splay),
        },
        Event::Claim(special) => {
            let thing = Thing::Special(special.name().into());
            EffectKind::Cards(
                Verb::Achieve,
                vec![Item {
                    thing,
                    source: None,
                }],
            )
        }
        Event::Decline(_) => EffectKind::Decline,
        Event::Dogma(_) | Event::DogmaEnd | Event::Begin(..) | Event::End => return None,
    })
}

/// The verb for doing this, or where the card is transferred to.
pub(crate) fn verb(how: Do) -> Result<Verb, Place> {
    let to = |p: Player, zone| {
        Err(Place {
            player: Some(seat(p)),
            zone: Some(zone),
        })
    };
    match how {
        Do::Meld => Ok(Verb::Meld),
        Do::Tuck => Ok(Verb::Tuck),
        Do::Score => Ok(Verb::Score),
        Do::Return => Ok(Verb::Return),
        Do::Junk => Ok(Verb::Junk),
        Do::Achieve => Ok(Verb::Achieve),
        Do::Transfer(fx::Place::Hand(p)) => to(p, Zone::Hand),
        Do::Transfer(fx::Place::Score(p)) => to(p, Zone::Score),
        Do::Transfer(fx::Place::Board(p)) => to(p, Zone::Board),
    }
}

fn seen_id(card: &Shown, viewer: Viewer) -> Option<CardCode> {
    card.id.filter(|_| card.seen.by(viewer)).map(code)
}

fn draw(card: &Shown, viewer: Viewer) -> Draw {
    Draw {
        back: Back {
            set: None,
            age: card.card.age(),
        },
        identity: seen_id(card, viewer),
    }
}

fn item(card: &Shown, viewer: Viewer) -> Item {
    Item {
        thing: match seen_id(card, viewer) {
            Some(id) => Thing::Card(id),
            None => hidden(card.card.age()),
        },
        source: None,
    }
}
