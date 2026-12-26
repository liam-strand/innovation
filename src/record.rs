//! Writes a game down in the notation.

use crate::convert::{self, Wording, block_header, code, hidden, seat, wording};
use crate::event::{Do, Event, Shown};
use crate::game::{Game, Happened};
use crate::notation::ast::*;
use crate::state::SpecialPlace;
use crate::types::{GameOver, Player, Viewer};

impl Game {
    /// The game so far, as this viewer could have written it down.
    pub fn record(&self, viewer: Viewer) -> Record {
        let mut record = Record::default();
        let tag = |name: &str, value: String| Tag {
            name: name.into(),
            value,
        };
        record.tags.push(tag("View", viewer.to_string()));
        if let Some(text) = self.start_position(viewer) {
            let words: Vec<&str> = text.split_whitespace().collect();
            record.tags.push(tag("Position", words.join(" ")));
        }
        for happened in self.history() {
            match happened {
                Happened::Setup(events) => record.setup = setup(&events, viewer),
                Happened::Concession(p) => {
                    let entry = Entry::Concede(seat(p), Pos::default());
                    record.entries.push(entry);
                }
                Happened::Action {
                    round,
                    player,
                    events,
                } => {
                    let action = action(&events, viewer, player);
                    let player = seat(player);
                    match record.entries.last_mut() {
                        Some(Entry::Turn(t)) if t.round == round && t.player == player => {
                            t.actions.push(action);
                        }
                        _ => record.entries.push(Entry::Turn(Turn {
                            round,
                            player,
                            free: None,
                            actions: vec![action],
                            pos: Pos::default(),
                        })),
                    }
                }
            }
        }
        record.result = self.result().map(result);
        record
    }
}

pub(crate) fn result(over: &GameOver) -> GameResult {
    GameResult {
        winners: over.winner.map(seat).into_iter().collect(),
        reason: Some(over.reason),
        pos: Pos::default(),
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

fn action(events: &[Event], viewer: Viewer, actor: Player) -> Action {
    let mut rest = events[1..].iter();
    let kind = match &events[0] {
        Event::Draw(card) => ActionKind::Draw(draw(card, viewer)),
        Event::Move { how, card, .. } => match how {
            Do::Meld => ActionKind::Meld(item(card, viewer)),
            _ => ActionKind::Achieve(item(card, viewer)),
        },
        Event::Dogma(id) => ActionKind::Dogma(Dogma {
            card: code(*id),
            modifiers: Vec::new(),
            blocks: blocks(&mut rest, viewer),
        }),
        other => unreachable!("{other:?} doesn't start an action"),
    };
    let after = effects(&mut rest, viewer, actor);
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
        let effects = effects(events, viewer, *player);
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

/// Reads up to the end of a step.
fn effects(events: Events, viewer: Viewer, actor: Player) -> Vec<Effect> {
    let mut effects: Vec<Effect> = Vec::new();
    while let Some(event) = events.next() {
        let kind = match event {
            Event::End => break,
            Event::Decline(seen) if !seen.by(viewer) => continue,
            Event::Begin(player, _) => {
                let inside = self::effects(events, viewer, *player);
                EffectKind::Aside(seat(*player), inside)
            }
            Event::Dogma(id) => EffectKind::Dogma(Dogma {
                card: code(*id),
                modifiers: Vec::new(),
                blocks: blocks(events, viewer),
            }),
            event => {
                let mut kind = simple(event, viewer).expect("the rest are simple");
                add_source(&mut kind, event, viewer, actor);
                kind
            }
        };
        if let Some(last) = effects.last_mut()
            && merge(&mut last.kind, &kind)
        {
            continue;
        }
        effects.push(Effect {
            kind,
            pos: Pos::default(),
        });
    }
    effects
}

/// Cards are assumed to come from the acting player's hand. If one came from
/// another hand or a score pile that the viewer can't look into, say so.
fn add_source(kind: &mut EffectKind, event: &Event, viewer: Viewer, actor: Player) {
    let Event::Move { from, .. } = event else {
        return;
    };
    let Some(owner) = from.looker() else {
        return;
    };
    if *from == actor.hand() || viewer.includes(owner) {
        return;
    }
    let items = match kind {
        EffectKind::Cards(_, items) | EffectKind::Transfer(items, _) => items,
        // One side of an exchange is empty.
        EffectKind::Exchange(mine, theirs) if mine.is_empty() => theirs,
        EffectKind::Exchange(mine, _) => mine,
        _ => return,
    };
    if let Some(item) = items.first_mut() {
        let place = Place {
            player: (owner != actor).then(|| seat(owner)),
            zone: Some(convert::zone(*from)),
        };
        item.source = Some(Source { place, nth: None });
    }
}

/// Several cards in a row share a verb: r B001,B002. Returns false if these two
/// effects can't.
fn merge(last: &mut EffectKind, next: &EffectKind) -> bool {
    match (last, next) {
        (EffectKind::Cards(a, items), EffectKind::Cards(b, more))
            if a == b && *a != Verb::Achieve =>
        {
            items.extend_from_slice(more);
            true
        }
        (EffectKind::Transfer(items, a), EffectKind::Transfer(more, b)) if a == b => {
            items.extend_from_slice(more);
            true
        }
        (EffectKind::Exchange(mine, theirs), EffectKind::Exchange(more, others))
            if theirs.is_empty() || more.is_empty() =>
        {
            mine.extend_from_slice(more);
            theirs.extend_from_slice(others);
            true
        }
        _ => false,
    }
}

/// How to write an event that doesn't contain others.
pub(crate) fn simple(event: &Event, viewer: Viewer) -> Option<EffectKind> {
    Some(match event {
        Event::Draw(card) => EffectKind::Draw(draw(card, viewer)),
        Event::Reveal(card) => EffectKind::Cards(Verb::Reveal, vec![item(card, viewer)]),
        Event::Move { how, card, .. } => {
            let items = vec![item(card, viewer)];
            match wording(*how) {
                Wording::Verb(verb) => EffectKind::Cards(verb, items),
                Wording::TransferTo(place) => EffectKind::Transfer(items, place),
                Wording::Give => EffectKind::Exchange(items, Vec::new()),
                Wording::Take => EffectKind::Exchange(Vec::new(), items),
                Wording::SelfExecute => unreachable!("written as a dogma"),
            }
        }
        Event::Splay(color, splay) => EffectKind::Splay {
            board: None,
            color: *color,
            splay: *splay,
        },
        Event::JunkDeck(age) => EffectKind::JunkDeck(Back {
            set: None,
            age: *age,
        }),
        Event::Special(special, place) => {
            let items = vec![Item {
                thing: Thing::Special(special.name().into()),
                source: None,
            }];
            match place {
                SpecialPlace::Claimed(_) => EffectKind::Cards(Verb::Achieve, items),
                SpecialPlace::Junked => EffectKind::Cards(Verb::Junk, items),
                SpecialPlace::Available => {
                    let zone = Some(Zone::Available);
                    EffectKind::Transfer(items, Place { player: None, zone })
                }
            }
        }
        Event::Choose(choice) => {
            let choice = convert::choice(*choice).expect("only written choices are events");
            EffectKind::Choose(vec![choice])
        }
        Event::Decline(_) => EffectKind::Decline,
        Event::Dogma(_) | Event::DogmaEnd | Event::Begin(..) | Event::End => return None,
    })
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
