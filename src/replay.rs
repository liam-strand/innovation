//! Replays a written record, checking every step against the rules.
//!
//! The engine runs the game. Whenever it needs a decision, the replayer looks
//! at what the log says next; and whatever the engine says happened has to be
//! what the log says happened.
//!
//! A log can leave out what its writer couldn't see. Cards then stay
//! unidentified until the log shows them, and choices that can't be fully
//! checked are listed in [`Replay::unverified`].

use crate::cards::CardId;
use crate::event::{Event, Shown, Step};
use crate::fx::{Choice, Decision, Do, Opt, Purpose, Stop};
use crate::game::{Game, IllegalMove};
use crate::notation::ast::{self, *};
use crate::notation::{self, line_column};
use crate::position::{card_id, player};
use crate::record;
use crate::rules::{ActionKind as Kind, Fact};
use crate::state::{Card, Player, Special, State, Viewer};
use std::fmt;

/// A replayed game.
pub struct Replay {
    /// Where the log ends.
    pub game: Game,
    /// The game just before each action, in order.
    pub before: Vec<Game>,
    /// Choices that may have been illegal, for all the log tells us.
    pub unverified: Vec<Note>,
    /// Whose view of the game the log is.
    pub viewer: Viewer,
}

/// Something to say about a place in the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub line: usize,
    pub column: usize,
    /// Such as "3.p2, action 1".
    pub during: String,
    pub message: String,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: ", self.line, self.column)?;
        if !self.during.is_empty() {
            write!(f, "{}: ", self.during)?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Note {}

/// Replays a record, stopping at the first thing the rules don't allow.
pub fn replay(text: &str) -> Result<Replay, Note> {
    let document = notation::parse(text).map_err(|e| Note {
        line: e.line,
        column: e.column,
        during: String::new(),
        message: e.message,
    })?;
    let Document::Record(record) = document else {
        return Err(Note {
            line: 1,
            column: 1,
            during: String::new(),
            message: "this is a position, not a game record".into(),
        });
    };
    let mut during = String::new();
    replay_record(&record, text, &mut during).map_err(|e| note(text, e, &during))
}

fn note(text: &str, (pos, message): Problem, during: &str) -> Note {
    let (line, column) = line_column(text, pos.0);
    Note {
        line,
        column,
        during: during.to_string(),
        message,
    }
}

type Problem = (Pos, String);
type Checked<T = ()> = Result<T, Problem>;

fn at(pos: Pos) -> impl Fn(IllegalMove) -> Problem {
    move |e| (pos, e.0)
}

fn replay_record(record: &Record, text: &str, during: &mut String) -> Checked<Replay> {
    let start = Pos(0);
    let tag = |name: &str| record.tags.iter().find(|t| t.name == name);
    let viewer = match tag("View").map(|t| t.value.as_str()) {
        None | Some("public") => Viewer::Public,
        Some("full") => Viewer::Full,
        Some(seat) => {
            let number = seat.strip_prefix('p').and_then(|n| n.parse().ok());
            let player = number.and_then(Player::from_seat);
            Viewer::Seat(player.ok_or((
                start,
                format!("[View \"{seat}\"]: expected \"full\", \"public\" or a player"),
            ))?)
        }
    };
    if let Some(sets) = tag("Sets")
        && sets.value != "Base"
    {
        return Err((start, "only the base set is supported so far".into()));
    }

    let mut game = match (tag("Position"), &record.setup[..]) {
        (Some(tag), []) => {
            let wrong = |e: String| (start, format!("in the Position tag: {e}"));
            match notation::parse(&tag.value) {
                Ok(Document::Position(p)) => Game::from_position(&p).map_err(wrong)?,
                Ok(_) => return Err(wrong("this isn't a position".into())),
                Err(e) => return Err(wrong(e.message)),
            }
        }
        (None, []) => {
            return Err((
                start,
                "the record has to begin with the starting melds (0. p1 m ...) or a Position tag"
                    .into(),
            ));
        }
        (None, setup) => {
            *during = "0.".into();
            replay_setup(setup, viewer)?
        }
        (Some(_), [first, ..]) => {
            let why = "a game from a Position has no starting melds";
            return Err((first.pos, why.into()));
        }
    };

    let mut before = Vec::new();
    let mut unverified = Vec::new();
    for entry in &record.entries {
        match entry {
            Entry::Concede(who, pos) => {
                *during = format!("{who} concedes");
                let who = player(*who).map_err(|e| (*pos, e))?;
                game = game.concede(who).map_err(at(*pos))?;
            }
            Entry::Turn(turn) => {
                *during = format!("{}.{}", turn.round, turn.player);
                if turn.free.is_some() {
                    return Err((turn.pos, "free actions need the Artifacts expansion".into()));
                }
                for (action, number) in turn.actions.iter().zip(1..) {
                    *during = format!("{}.{}, action {number}", turn.round, turn.player);
                    check_turn(&game, turn, action.pos)?;
                    before.push(game.clone());
                    let mut replayer = Replayer {
                        acting: vec![game.state().turn],
                        game,
                        viewer,
                        log: Log::new(action),
                        notes: Vec::new(),
                    };
                    replayer.run(action)?;
                    game = replayer.game;
                    let notes = replayer.notes.into_iter();
                    unverified.extend(notes.map(|n| note(text, n, during)));
                }
            }
        }
    }
    *during = String::new();
    if let Some(result) = &record.result {
        check_result(&mut game, result)?;
    }
    Ok(Replay {
        game,
        before,
        unverified,
        viewer,
    })
}

fn replay_setup(setup: &[Initial], viewer: Viewer) -> Checked<Game> {
    let n = setup.len() as u8;
    let last = setup.last().expect("not empty");
    if !(2..=3).contains(&n) {
        return Err((last.pos, "only 2 or 3 players are supported so far".into()));
    }
    let mut game = Game::begin(State::new(n), Kind::Setup);
    for (initial, number) in setup.iter().zip(1..) {
        let pos = initial.pos;
        if initial.player.0 != number {
            return Err((
                pos,
                format!("expected p{number}: list players in seat order"),
            ));
        }
        let who = player(initial.player).map_err(|e| (pos, e))?;
        let must_say = viewer == Viewer::Full || viewer == Viewer::Seat(who);
        if initial.hand.is_none() && must_say {
            let why = "the log has to give the card kept in hand: p1 m B012 (B007)";
            return Err((pos, why.into()));
        }
        let hand: Vec<Card> = game.state().cards(who.hand()).collect();
        for (&card, code) in hand.iter().zip([Some(initial.meld), initial.hand]) {
            if let Some(code) = code {
                let id = Some(card_id(code).map_err(|e| (pos, e))?);
                game.learn(Fact { at: 0, card, id }).map_err(at(pos))?;
            }
        }
        game.answer(Choice::Card(hand[0])).map_err(at(pos))?;
    }
    game.next_action();
    Ok(game)
}

fn check_turn(game: &Game, turn: &Turn, pos: Pos) -> Checked {
    if game.result().is_some() {
        return Err((pos, "the game is already over".into()));
    }
    let state = game.state();
    if state.turn.seat() == turn.player.0 && state.round == turn.round {
        return Ok(());
    }
    let left = match state.actions_left {
        1 => "1 action",
        _ => "2 actions",
    };
    Err((
        pos,
        format!("it's {}.{}, with {left} left", state.round, state.turn),
    ))
}

fn check_result(game: &mut Game, result: &GameResult) -> Checked {
    let pos = result.pos;
    // The draw that ends a game has no card to write down.
    if game.result().is_none()
        && let Ok(after) = game.play(Choice::Draw)
        && after.result().is_some()
    {
        *game = after;
    }
    let Some(over) = game.result() else {
        return Err((pos, "by the rules, the game isn't over yet".into()));
    };
    let actual = GameResult {
        winners: over.winner.map(crate::position::seat).into_iter().collect(),
        reason: Some(record::reason(over.reason)),
        pos,
    };
    if actual.winners != result.winners || result.reason.is_some_and(|r| Some(r) != actual.reason) {
        return Err((pos, format!("by the rules, the result is {actual}")));
    }
    Ok(())
}

// ---- Reading the log step by step ----

/// Something the log says happened, down to a single card.
#[derive(Clone, Copy)]
enum Said<'a> {
    Draw(&'a Draw),
    /// The Meld action.
    Meld(CardCode),
    Card(Verb, &'a Item),
    Transfer(&'a Item, ast::Place),
    Dogma(&'a Dogma),
    Aside(ast::Seat, &'a [Effect]),
    Other(&'a EffectKind),
}

enum Frame<'a> {
    /// The action itself.
    Main(Said<'a>, Pos),
    /// Effects, of which we're at this one and this item of it.
    List {
        effects: &'a [Effect],
        at: usize,
        item: usize,
        /// Where to point if there should be more.
        from: Pos,
    },
    /// The blocks of a dogma that are still to come.
    Blocks(&'a [Block], Pos),
}

struct Log<'a> {
    /// Innermost last.
    frames: Vec<Frame<'a>>,
}

impl<'a> Log<'a> {
    fn new(action: &'a ast::Action) -> Log<'a> {
        let after = action.triggered.as_deref().unwrap_or_default();
        let mut log = Log { frames: Vec::new() };
        log.open(after, action.pos);
        let main = match &action.kind {
            ast::ActionKind::Draw(draw) => Some(Said::Draw(draw)),
            ast::ActionKind::Achieve(item) => Some(Said::Card(Verb::Achieve, item)),
            ast::ActionKind::Dogma(dogma) => Some(Said::Dogma(dogma)),
            ast::ActionKind::Meld(code, _) => Some(Said::Meld(*code)),
            // Refused when it comes to choosing the action.
            _ => None,
        };
        log.frames
            .extend(main.map(|said| Frame::Main(said, action.pos)));
        log
    }

    fn open(&mut self, effects: &'a [Effect], from: Pos) {
        self.frames.push(Frame::List {
            effects,
            at: 0,
            item: 0,
            from,
        });
    }

    /// What the log says next, if anything.
    fn peek(&self) -> Option<Said<'a>> {
        match self.frames.last()? {
            Frame::Main(said, _) => Some(*said),
            Frame::Blocks(..) => None,
            Frame::List {
                effects, at, item, ..
            } => Some(match &effects.get(*at)?.kind {
                EffectKind::Draw(draw) => Said::Draw(draw),
                EffectKind::Cards(verb, items) => Said::Card(*verb, &items[*item]),
                EffectKind::Transfer(items, place) => Said::Transfer(&items[*item], *place),
                EffectKind::Dogma(dogma) => Said::Dogma(dogma),
                EffectKind::Aside(player, effects) => Said::Aside(*player, effects),
                other => Said::Other(other),
            }),
        }
    }

    fn next(&mut self) {
        match self.frames.last_mut() {
            Some(Frame::List {
                effects, at, item, ..
            }) => {
                let count = match &effects[*at].kind {
                    EffectKind::Cards(_, items) | EffectKind::Transfer(items, _) => items.len(),
                    _ => 1,
                };
                *item += 1;
                if *item == count {
                    *at += 1;
                    *item = 0;
                }
            }
            Some(Frame::Main(..)) => {
                self.frames.pop();
            }
            _ => unreachable!("nothing was said"),
        }
    }

    fn pos(&self) -> Pos {
        match self.frames.last() {
            Some(Frame::Main(_, pos) | Frame::Blocks([], pos)) => *pos,
            Some(Frame::Blocks([block, ..], _)) => block.pos,
            Some(Frame::List {
                effects, at, from, ..
            }) => match effects.get(*at) {
                Some(effect) => effect.pos,
                None => effects.last().map_or(*from, |e| e.pos),
            },
            None => Pos(0),
        }
    }

    /// Leaves the innermost frame, which must have been read completely.
    fn close(&mut self) -> Checked {
        let pos = self.pos();
        match self.frames.last() {
            Some(Frame::Blocks([block, ..], _)) => {
                let block = Block {
                    effects: Vec::new(),
                    ..block.clone()
                };
                let header = block.to_string();
                let header = header.trim_end_matches("{}");
                return Err((pos, format!("nobody carries out {header} at this point")));
            }
            Some(Frame::Blocks([], _)) => {}
            _ => {
                if let Some(said) = self.peek() {
                    let said = describe(said);
                    return Err((pos, format!("nothing more happens here, not \"{said}\"")));
                }
            }
        }
        self.frames.pop();
        Ok(())
    }
}

fn describe(said: Said) -> String {
    let effect = |kind| {
        let pos = Pos(0);
        Effect { kind, pos }.to_string()
    };
    match said {
        Said::Draw(draw) => effect(EffectKind::Draw(draw.clone())),
        Said::Meld(code) => format!("m {code}"),
        Said::Card(verb, item) => effect(EffectKind::Cards(verb, vec![item.clone()])),
        Said::Transfer(item, place) => effect(EffectKind::Transfer(vec![item.clone()], place)),
        Said::Dogma(dogma) => format!("x {}", dogma.card),
        Said::Aside(player, _) => format!("{player}{{...}}"),
        Said::Other(kind) => effect(kind.clone()),
    }
}

fn describe_event(event: &Event) -> String {
    match event {
        Event::Dogma(id) => format!("x {id}"),
        Event::Begin(player, _) => format!("{player}{{...}}"),
        other => {
            let kind = record::simple(other, Viewer::Full).expect("handled above");
            let pos = Pos(0);
            Effect { kind, pos }.to_string()
        }
    }
}

// ---- Replaying one action ----

struct Replayer<'a> {
    game: Game,
    viewer: Viewer,
    log: Log<'a>,
    /// Whose effect or action we're in, innermost last.
    acting: Vec<Player>,
    notes: Vec<Problem>,
}

/// What came of looking for the card the log means.
enum Found {
    Card(Opt),
    /// We learned something, so look again.
    Learned,
    /// The reason it isn't an option.
    Nothing(String),
}

impl<'a> Replayer<'a> {
    fn run(&mut self, action: &'a ast::Action) -> Checked {
        self.take_action(action)?;
        let mut done = 0;
        // Why the log's next step couldn't be chosen, in case nothing else
        // explains it.
        let mut doubt: Option<String> = None;
        loop {
            while let Some(event) = self.game.events().get(done).copied() {
                if self.identify(&event, done)? {
                    continue;
                }
                self.check(&event).map_err(|(pos, why)| match &doubt {
                    Some(doubt) => (pos, format!("{why} ({doubt})")),
                    None => (pos, why),
                })?;
                done += 1;
            }
            match self.game.stop().cloned() {
                None => {
                    self.finish(&doubt)?;
                    self.game.next_action();
                    return Ok(());
                }
                Some(Stop::Over(_)) => return self.finish(&doubt),
                Some(Stop::Decide(decision)) => {
                    if let Some(why) = self.decide(&decision)? {
                        doubt = Some(why);
                    }
                }
                Some(Stop::Identify(card)) => {
                    let id = self.said_id()?;
                    let why = "the log has to say which card this is";
                    let id = id.ok_or((self.log.pos(), why.to_string()))?;
                    self.learn(card, Some(id))?;
                }
                Some(Stop::Illegal(why)) => return Err((self.log.pos(), why)),
            }
        }
    }

    fn finish(&mut self, doubt: &Option<String>) -> Checked {
        while !self.log.frames.is_empty() {
            self.log.close().map_err(|(pos, why)| match doubt {
                Some(doubt) => (pos, format!("{why} ({doubt})")),
                None => (pos, why),
            })?;
        }
        Ok(())
    }

    /// Chooses what the player spends the action on.
    fn take_action(&mut self, action: &'a ast::Action) -> Checked {
        let pos = action.pos;
        let refuse = |why: String| Err((pos, why));
        let unsupported = || refuse("only the base set is supported so far".into());
        let choice = match &action.kind {
            ast::ActionKind::Draw(_) => Choice::Draw,
            ast::ActionKind::Meld(_, Some(_)) => return unsupported(),
            ast::ActionKind::Meld(code, None) => {
                let item = Item {
                    thing: Thing::Card(*code),
                    source: None,
                };
                self.pick(&item, pos, |c| match c {
                    Choice::Card(card) => Some(card),
                    _ => None,
                })?
            }
            ast::ActionKind::Achieve(item) => self.pick(item, pos, |c| match c {
                Choice::Achieve(card) => Some(card),
                _ => None,
            })?,
            ast::ActionKind::Dogma(dogma) => {
                let id = card_id(dogma.card).map_err(|e| (pos, e))?;
                if !dogma.modifiers.is_empty() {
                    return refuse("dogma modifiers aren't supported yet".into());
                }
                let state = self.game.state();
                let top = (state.tops(state.turn)).find(|&c| state.identity(c) == Some(id));
                match top {
                    None => {
                        let who = state.turn;
                        return refuse(format!("{id:?} isn't a top card on {who}'s board"));
                    }
                    Some(_) if !id.def().is_playable() => {
                        return refuse(format!("the engine doesn't know how to use {id:?} yet"));
                    }
                    Some(card) => Choice::Dogma(card),
                }
            }
            _ => return unsupported(),
        };
        self.game.answer(choice).map_err(at(pos))
    }

    /// Finds an option of the current decision by the card the log gives.
    fn pick(
        &mut self,
        item: &Item,
        pos: Pos,
        card_of: impl Fn(Choice) -> Option<Card> + Copy,
    ) -> Checked<Choice> {
        loop {
            let decision = self.game.decision().expect("a turn starts with a choice");
            let decision = decision.clone();
            match self.find(&decision, item, card_of).map_err(|e| (pos, e))? {
                Found::Card(option) => return Ok(option.choice),
                Found::Learned => {}
                Found::Nothing(why) => return Err((pos, why)),
            }
        }
    }

    /// Answers a decision that comes up during an effect. Returns the reason
    /// if the log's next step looked like the answer but couldn't be.
    fn decide(&mut self, decision: &Decision) -> Checked<Option<String>> {
        let pos = self.log.pos();
        let decline = decision
            .options
            .iter()
            .find(|o| o.choice == Choice::Decline);
        let mut doubt = None;
        let mut answer = None;
        match (decision.purpose, self.log.peek()) {
            (Purpose::Card(how), Some(said)) => {
                let item = match (said, record::verb(how)) {
                    (Said::Card(verb, item), Ok(wanted)) if verb == wanted => Some(item),
                    (Said::Transfer(item, place), Err(wanted)) if self.is_place(place, wanted) => {
                        Some(item)
                    }
                    _ => None,
                };
                if let Some(item) = item {
                    let card_of = |c| match c {
                        Choice::Card(card) => Some(card),
                        _ => None,
                    };
                    match self.find(decision, item, card_of).map_err(|e| (pos, e))? {
                        Found::Card(option) => answer = Some(option),
                        Found::Learned => return Ok(None),
                        Found::Nothing(why) => doubt = Some(why),
                    }
                }
            }
            (
                Purpose::Splay(splay),
                Some(Said::Other(&EffectKind::Splay {
                    color, splay: said, ..
                })),
            ) if said == Some(splay) => {
                let wanted = Choice::Color(color);
                answer = decision
                    .options
                    .iter()
                    .find(|o| o.choice == wanted)
                    .copied();
                if answer.is_none() {
                    doubt = Some(format!("{color:?} can't be splayed that way"));
                }
            }
            _ => {}
        }
        let Some(option) = answer.or(decline.copied()) else {
            let what = match decision.purpose {
                Purpose::Card(how) => match record::verb(how) {
                    Ok(verb) => format!("choose a card for \"{}\"", verb.letter()),
                    Err(place) => format!("choose a card to transfer to {place}"),
                },
                _ => "choose".to_string(),
            };
            let who = decision.player;
            let why = doubt.map_or(String::new(), |d| format!(": {d}"));
            return Err((pos, format!("{who} has to {what} here{why}")));
        };
        if !option.sure {
            self.notes.push((
                pos,
                match option.choice {
                    Choice::Decline => format!("{} may have had a card to use", decision.player),
                    _ => "this card may not qualify".into(),
                },
            ));
        }
        self.game.answer(option.choice).map_err(at(pos))?;
        Ok(doubt)
    }

    /// Finds the option that a written card stands for.
    fn find(
        &mut self,
        decision: &Decision,
        item: &Item,
        card_of: impl Fn(Choice) -> Option<Card>,
    ) -> Result<Found, String> {
        let state = *self.game.state();
        let options = || {
            let with_card = |&o: &Opt| card_of(o.choice).map(|card| (o, card));
            decision.options.iter().filter_map(with_card)
        };
        if let Some(source) = &item.source {
            self.check_source(source, decision)?;
        }
        let nth = item.source.as_ref().and_then(|s| s.nth);
        // The option for the nth of the cards that look like this one.
        let count_off = |card: Card, nth: u32| {
            let alike = state.cards(state.zone_of(card));
            let mut alike = alike.filter(|c| c.age() == card.age());
            let chosen = alike.nth((nth as usize).checked_sub(1)?)?;
            options().find(|&(_, c)| c == chosen)
        };
        match &item.thing {
            Thing::Card(code) => {
                let id = card_id(*code)?;
                if let Some(card) = state.find(id) {
                    return Ok(match options().find(|&(_, c)| c == card) {
                        Some((option, _)) => Found::Card(option),
                        None => Found::Nothing(format!("{id:?} can't be chosen here")),
                    });
                }
                let could_be =
                    |&(_, c): &(Opt, Card)| c.age() == id.def().age && state.identity(c).is_none();
                let Some((_, card)) = options().find(could_be) else {
                    return Ok(Found::Nothing(format!("{id:?} can't be chosen here")));
                };
                self.learn(card, Some(id)).map_err(|(_, why)| why)?;
                Ok(Found::Learned)
            }
            Thing::Hidden(back) if back.set.is_none_or(|s| s == Set::Base) => {
                let same_age: Vec<_> = options().filter(|(_, c)| c.age() == back.age).collect();
                let Some(&(option, card)) = same_age.first() else {
                    let why = format!("there is no {} to choose here", back.age);
                    return Ok(Found::Nothing(why));
                };
                if let Some(nth) = nth {
                    let chosen = count_off(card, nth);
                    let (option, _) = chosen.ok_or(format!("card {nth} can't be chosen here"))?;
                    return Ok(Found::Card(option));
                }
                let known: Vec<Card> = (state.lookalikes(card).into_iter().chain([card]))
                    .filter(|&c| state.identity(c).is_some())
                    .collect();
                if same_age.len() == 1 || known.is_empty() {
                    return Ok(Found::Card(option));
                }
                let theirs = Viewer::Seat(decision.player);
                if self.viewer == Viewer::Full || self.viewer == theirs {
                    return Err(format!("the log has to say which {} this is", back.age));
                }
                // We knew some of these cards, but not which one was used.
                for card in known {
                    self.learn(card, None).map_err(|(_, why)| why)?;
                }
                Ok(Found::Learned)
            }
            thing => Err(format!("{thing} can't be replayed: give at least the age")),
        }
    }

    fn check_source(&self, source: &Source, decision: &Decision) -> Result<(), String> {
        let state = self.game.state();
        let place = source.place;
        let cards = decision.options.iter().filter_map(|o| match o.choice {
            Choice::Card(card) | Choice::Achieve(card) => Some(card),
            _ => None,
        });
        let mut zones = cards.map(|card| state.zone_of(card));
        let fits = |zone: crate::state::Zone| {
            use crate::state::Zone as Z;
            let kind = match zone {
                Z::Deck(_) => ast::Zone::Deck,
                Z::Available => ast::Zone::Available,
                Z::Junk => ast::Zone::Junk,
                Z::Hand(_) => ast::Zone::Hand,
                Z::Score(_) => ast::Zone::Score,
                Z::Achievements(_) => ast::Zone::Achievements,
                Z::Pile(..) => ast::Zone::Board,
            };
            let owner = zone.owner().unwrap_or(decision.player);
            let named = place.player.map_or(decision.player.seat(), |p| p.0);
            owner.seat() == named && place.zone.is_none_or(|z| z == kind)
        };
        match zones.any(fits) {
            true => Ok(()),
            false => Err(format!("the card doesn't come from {place}")),
        }
    }

    fn learn(&mut self, card: Card, id: Option<CardId>) -> Checked {
        let fact = Fact {
            at: self.game.events().len(),
            card,
            id,
        };
        self.game.learn(fact).map_err(at(self.log.pos()))
    }

    /// The card that the log names next.
    fn said_id(&self) -> Checked<Option<CardId>> {
        let code = match self.log.peek() {
            Some(Said::Draw(draw)) => draw.identity,
            Some(Said::Card(_, item) | Said::Transfer(item, _)) => match item.thing {
                Thing::Card(code) => Some(code),
                _ => None,
            },
            _ => None,
        };
        let id = code.map(card_id).transpose();
        id.map_err(|e| (self.log.pos(), e))
    }

    /// If the log names a card that we didn't know yet, takes note. Says
    /// whether it did.
    fn identify(&mut self, event: &Event, index: usize) -> Checked<bool> {
        let (Event::Draw(shown) | Event::Reveal(shown) | Event::Move { card: shown, .. }) = event
        else {
            return Ok(false);
        };
        if shown.id.is_some() {
            return Ok(false);
        }
        let pos = self.log.pos();
        match self.said_id()? {
            Some(id) => {
                let fact = Fact {
                    at: index,
                    card: shown.card,
                    id: Some(id),
                };
                self.game.learn(fact).map_err(at(pos))?;
                Ok(true)
            }
            None if shown.seen.by(self.viewer) => {
                let what = describe_event(event);
                let why = format!("the log has to say which card this is: {what}");
                Err((pos, why))
            }
            None => Ok(false),
        }
    }

    /// Checks that an event is what the log says happened, and moves on.
    fn check(&mut self, event: &Event) -> Checked {
        let pos = self.log.pos();
        let said = self.log.peek();
        let matches = match (event, said) {
            (Event::Draw(card), Some(Said::Draw(draw))) => {
                let back = hidden_matches(draw.back, card);
                back && draw
                    .identity
                    .is_none_or(|code| card_id(code).ok() == card.id)
            }
            (
                Event::Move {
                    how: Do::Meld,
                    card,
                    ..
                },
                Some(Said::Meld(code)),
            ) => card_id(code).ok() == card.id,
            (Event::Move { how, card, .. }, Some(said)) => match (said, record::verb(*how)) {
                (Said::Card(verb, item), Ok(wanted)) => verb == wanted && is_card(item, card),
                (Said::Transfer(item, place), Err(wanted)) => {
                    self.is_place(place, wanted) && is_card(item, card)
                }
                _ => false,
            },
            (Event::Reveal(card), Some(Said::Card(Verb::Reveal, item))) => is_card(item, card),
            (Event::Splay(color, splay), Some(Said::Other(kind))) => {
                *kind
                    == EffectKind::Splay {
                        board: None,
                        color: *color,
                        splay: Some(*splay),
                    }
            }
            (Event::Claim(special), Some(Said::Card(Verb::Achieve, item))) => {
                matches!(&item.thing, Thing::Special(n) if Special::from_name(n) == Some(*special))
            }
            (Event::Decline(_), Some(Said::Other(EffectKind::Decline))) => true,
            // Not worth insisting on.
            (Event::Decline(_), _) => return Ok(()),
            (Event::Dogma(id), Some(Said::Dogma(dogma))) if card_id(dogma.card) == Ok(*id) => {
                self.log.next();
                self.log.frames.push(Frame::Blocks(&dogma.blocks, pos));
                return Ok(());
            }
            (Event::Begin(player, Step::Aside), Some(Said::Aside(who, effects)))
                if who.0 == player.seat() =>
            {
                self.log.next();
                self.log.open(effects, pos);
                self.acting.push(*player);
                return Ok(());
            }
            (Event::Begin(_, Step::Aside), _) => false,
            (Event::Begin(player, step), _) => {
                self.begin_block(*player, *step);
                self.acting.push(*player);
                return Ok(());
            }
            (Event::End, _) => {
                self.acting.pop();
                return self.log.close();
            }
            (Event::DogmaEnd, _) => return self.log.close(),
            _ => false,
        };
        if matches {
            self.log.next();
            return Ok(());
        }
        let event = describe_event(event);
        Err((
            pos,
            match said {
                Some(said) => format!("expected \"{event}\", not \"{}\"", describe(said)),
                None => format!("the log leaves out \"{event}\""),
            },
        ))
    }

    /// Whether a written place means this one. A bare "hand" is the acting
    /// player's, and a bare "p2" leaves the zone to the card.
    fn is_place(&self, written: ast::Place, actual: ast::Place) -> bool {
        let acting = self.acting.last().map(|p| p.seat());
        let player = written.player.map(|p| p.0).or(acting);
        player == actual.player.map(|p| p.0) && written.zone.is_none_or(|z| Some(z) == actual.zone)
    }

    /// Goes into the block for this step, if the log has one.
    fn begin_block(&mut self, player: Player, step: Step) {
        let Some(Frame::Blocks(blocks, pos)) = self.log.frames.last_mut() else {
            unreachable!("steps are part of a dogma");
        };
        let mut from = *pos;
        let mut inside: &[Effect] = &[];
        if let [block, rest @ ..] = *blocks {
            let (kind, label) = record::block_header(step);
            let label_fits = block.label.is_none() || block.label == label;
            if block.kind == kind && label_fits && block.player.0 == player.seat() {
                (*blocks, inside, from) = (rest, &block.effects, block.pos);
            }
        }
        self.log.open(inside, from);
    }
}

fn hidden_matches(back: Back, card: &Shown) -> bool {
    back.set.is_none_or(|s| s == Set::Base) && back.age == card.card.age()
}

fn is_card(item: &Item, card: &Shown) -> bool {
    match item.thing {
        Thing::Card(code) => card_id(code).ok() == card.id,
        Thing::Hidden(back) => hidden_matches(back, card),
        _ => false,
    }
}
