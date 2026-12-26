//! Replays one action: plays what the log says, and checks that the log says
//! what happens.

use super::log::{Log, Said};
use super::{Checked, Problem, at};
use crate::cards::CardId;
use crate::convert::{self, ONLY_BASE, Wording, card_id, wording};
use crate::decision::{Choice, Decision, Opt, Purpose};
use crate::event::{Do, Event, Shown, Step};
use crate::fx::{Fact, Stop};
use crate::game::Game;
use crate::notation::ast::{self, Back, CardCode, EffectKind, Item, Thing, Verb};
use crate::record;
use crate::state::{Card, SpecialPlace};
use crate::types::{Player, Special, Viewer};

/// Returns the game after the action, and whatever we couldn't verify.
pub fn replay_action(
    game: &Game,
    action: &ast::Action,
    viewer: Viewer,
) -> Checked<(Game, Vec<Problem>)> {
    let mut replayer = Replayer {
        game: game.clone(),
        viewer,
        log: Log::new(action),
        acting: vec![game.state().turn()],
        doubt: None,
        unverified: Vec::new(),
    };
    replayer.take_action(action)?;
    replayer.run()?;
    Ok((replayer.game, replayer.unverified))
}

struct Replayer<'a> {
    game: Game,
    viewer: Viewer,
    log: Log<'a>,
    /// Whose effect or action we're in, innermost last.
    acting: Vec<Player>,
    /// Why the log's last attempt at a choice couldn't be one. Mentioned if
    /// something goes wrong later, as it may well be the reason.
    doubt: Option<String>,
    unverified: Vec<Problem>,
}

/// What came of looking for the card the log means.
enum Found {
    Option(Opt),
    /// We learned something, so look again.
    Learned,
    /// The reason it isn't an option.
    Nothing(String),
}

impl Replayer<'_> {
    /// Carries on from the choice of action until the action is over.
    fn run(&mut self) -> Checked {
        let mut checked = 0;
        loop {
            while let Some(&event) = self.game.events().get(checked) {
                if self.identify(&event, checked)? {
                    continue;
                }
                self.check(&event).map_err(|e| self.explain(e))?;
                checked += 1;
            }
            match self.game.stop().cloned() {
                None => {
                    self.log.finish().map_err(|e| self.explain(e))?;
                    self.game.next_action();
                    return Ok(());
                }
                Some(Stop::Over(_)) => {
                    return self.log.finish().map_err(|e| self.explain(e));
                }
                Some(Stop::Decide(decision)) => self.decide(&decision)?,
                Some(Stop::Identify(card)) => {
                    let Some(id) = self.said_id()? else {
                        return self.fail("the log has to say which card this is");
                    };
                    self.learn(card, Some(id))?;
                }
                Some(Stop::Illegal(why)) => return self.fail(why),
                Some(Stop::Lost | Stop::DogmaComplete) => unreachable!("the rules catch these"),
            }
        }
    }

    /// Reports a problem with what the log says next.
    fn fail<T>(&self, why: impl Into<String>) -> Checked<T> {
        Err((self.log.pos(), why.into()))
    }

    fn explain(&self, (pos, why): Problem) -> Problem {
        match &self.doubt {
            Some(doubt) => (pos, format!("{why} ({doubt})")),
            None => (pos, why),
        }
    }

    fn answer(&mut self, choice: Choice) -> Checked {
        self.game = self.game.answer(choice).map_err(at(self.log.pos()))?;
        Ok(())
    }

    // ---- Making the choices the log made ----

    /// Chooses what the player spends the action on.
    fn take_action(&mut self, action: &ast::Action) -> Checked {
        let choice = match &action.kind {
            ast::ActionKind::Draw(_) => Choice::Draw,
            ast::ActionKind::Meld(item) if item.source.is_none() => {
                self.pick(item, Choice::Card)?
            }
            ast::ActionKind::Achieve(item) => self.pick(item, Choice::Achieve)?,
            ast::ActionKind::Dogma(dogma) => self.pick_dogma(dogma)?,
            _ => return Err((action.pos, ONLY_BASE.into())),
        };
        self.answer(choice)
    }

    /// Finds the option of doing something with the card that the log gives.
    fn pick(&mut self, item: &Item, make: fn(Card) -> Choice) -> Checked<Choice> {
        loop {
            let decision = self.game.decision().expect("a turn starts with a choice");
            let decision = decision.clone();
            match self.find(&decision, item, make)? {
                Found::Option(option) => return Ok(option.choice),
                Found::Learned => {}
                Found::Nothing(why) => return self.fail(why),
            }
        }
    }

    fn pick_dogma(&self, dogma: &ast::Dogma) -> Checked<Choice> {
        let id = card_id(dogma.card).map_err(at(self.log.pos()))?;
        if !dogma.modifiers.is_empty() {
            return self.fail("dogma modifiers aren't supported yet");
        }
        let state = self.game.state();
        let who = state.turn();
        let Some(card) = state.tops(who).find(|&c| state.identity(c) == Some(id)) else {
            return self.fail(format!("{id:?} isn't a top card on {who}'s board"));
        };
        if !id.def().is_playable() {
            return self.fail(format!("the engine doesn't know how to use {id:?} yet"));
        }
        Ok(Choice::Dogma(card))
    }

    /// Answers a decision that comes up during an effect. If what the log says
    /// next can't be the answer, the player must have declined.
    fn decide(&mut self, decision: &Decision) -> Checked {
        let mut answer = None;
        let mut doubt = None;
        match decision.purpose {
            Purpose::Card(how) => {
                if let Some(item) = self.said_item(how) {
                    match self.find(decision, &item, Choice::Card)? {
                        Found::Option(option) => answer = Some(option),
                        Found::Learned => return Ok(()),
                        Found::Nothing(why) => doubt = Some(why),
                    }
                }
            }
            Purpose::Splay(wanted) => {
                if let Some(Said::Other(&EffectKind::Splay { color, splay, .. })) = self.log.peek()
                    && splay == Some(wanted)
                {
                    answer = decision.option(Choice::Color(color));
                    if answer.is_none() {
                        doubt = Some(format!("{color:?} can't be splayed that way"));
                    }
                }
            }
            Purpose::Special => {
                let special = self.said_special().map(|(special, _)| special);
                answer = special.and_then(|s| decision.option(Choice::Special(s)));
            }
            Purpose::May
            | Purpose::Value
            | Purpose::Alternative
            | Purpose::Color
            | Purpose::Player
            | Purpose::Icon => {
                if let Some(Said::Other(EffectKind::Choose(said))) = self.log.peek() {
                    let is_it =
                        |o: &&Opt| convert::choice(o.choice).is_some_and(|c| said[..] == [c]);
                    answer = decision.options.iter().find(is_it).copied();
                }
            }
            Purpose::Setup | Purpose::Action => {}
        }
        let who = decision.player;
        let Some(option) = answer.or(decision.option(Choice::Decline)) else {
            let what = match decision.purpose {
                Purpose::Card(how) => match wording(how) {
                    Wording::Verb(verb) => format!("choose a card for \"{verb}\""),
                    Wording::TransferTo(place) => format!("choose a card to transfer to {place}"),
                    Wording::Give | Wording::Take => "choose a card to exchange".into(),
                    Wording::SelfExecute => "choose a card to execute".into(),
                },
                _ => "choose".to_string(),
            };
            let why = doubt.map_or(String::new(), |d| format!(": {d}"));
            return self.fail(format!("{who} has to {what} here{why}"));
        };
        if !option.sure {
            let why = match option.choice {
                Choice::Decline => format!("{who} may have had a card to use"),
                _ => "this card may not qualify".into(),
            };
            self.unverified.push((self.log.pos(), why));
        }
        self.answer(option.choice)?;
        self.doubt = doubt.or(self.doubt.take());
        Ok(())
    }

    /// Finds the option that a written card stands for, among those that
    /// `make` makes.
    fn find(
        &mut self,
        decision: &Decision,
        item: &Item,
        make: fn(Card) -> Choice,
    ) -> Checked<Found> {
        let with_card = |&option: &Opt| {
            let card = option.choice.card()?;
            (option.choice == make(card)).then_some((option, card))
        };
        let mut options: Vec<(Opt, Card)> = decision.options.iter().filter_map(with_card).collect();
        let who = decision.player;
        if let Some(source) = &item.source {
            options.retain(|&(_, c)| self.is_in(c, source.place, who));
            if options.is_empty() {
                return self.fail(format!("the card doesn't come from {}", source.place));
            }
        } else if let Thing::Hidden(back) = item.thing {
            // An age alone means a card from the player's hand, if that can be.
            let state = self.game.state();
            let in_hand = |c: Card| state.zone_of(c) == who.hand();
            if options
                .iter()
                .any(|&(_, c)| c.age() == back.age && in_hand(c))
            {
                options.retain(|&(_, c)| in_hand(c));
            }
        }
        match &item.thing {
            Thing::Card(code) => self.find_named(&options, *code),
            Thing::Hidden(back) if back.is_base() => {
                let nth = item.source.as_ref().and_then(|s| s.nth);
                self.find_hidden(&options, back.age, nth)
            }
            thing => self.fail(format!("{thing} can't be replayed: give at least the age")),
        }
    }

    fn find_named(&mut self, options: &[(Opt, Card)], code: CardCode) -> Checked<Found> {
        let id = card_id(code).map_err(at(self.log.pos()))?;
        let state = self.game.state();
        let nothing = Found::Nothing(format!("{id:?} can't be chosen here"));
        if let Some(card) = state.find(id) {
            let option = options.iter().find(|&&(_, c)| c == card);
            return Ok(option.map_or(nothing, |&(option, _)| Found::Option(option)));
        }
        // It must be one that we didn't know yet.
        let could_be = |c: Card| c.age() == id.def().age && state.identity(c).is_none();
        let Some(&(_, card)) = options.iter().find(|&&(_, c)| could_be(c)) else {
            return Ok(nothing);
        };
        self.learn(card, Some(id))?;
        Ok(Found::Learned)
    }

    /// Finds a card of which the log gives only the age, and perhaps which one
    /// it is of those that look the same.
    fn find_hidden(
        &mut self,
        options: &[(Opt, Card)],
        age: u8,
        nth: Option<u32>,
    ) -> Checked<Found> {
        let state = self.game.state();
        let mut same_age = options.iter().filter(|(_, c)| c.age() == age);
        let Some(&(option, card)) = same_age.next() else {
            return Ok(Found::Nothing(format!("there is no {age} to choose here")));
        };
        if let Some(nth) = nth {
            let mut alike = state
                .cards(state.zone_of(card))
                .filter(|c| c.age() == age)
                .zip(1..);
            let chosen = alike.find(|&(_, number)| number == nth);
            let option = chosen.and_then(|(card, _)| options.iter().find(|&&(_, c)| c == card));
            return match option {
                Some(&(option, _)) => Ok(Found::Option(option)),
                None => self.fail(format!("card {nth} can't be chosen here")),
            };
        }
        let is_only_one = same_age.next().is_none();
        let known: Vec<Card> = (state.lookalikes(card).into_iter().chain([card]))
            .filter(|&c| state.identity(c).is_some())
            .collect();
        if is_only_one || known.is_empty() {
            return Ok(Found::Option(option));
        }
        let looker = state.zone_of(card).looker();
        if looker.is_some_and(|p| self.viewer.includes(p)) {
            return self.fail(format!("the log has to say which {age} this is"));
        }
        // We knew some of these cards, but not which one was used.
        let alike = |c| c == card || state.lookalikes(card).contains(&c);
        let choosable: Vec<Opt> = options
            .iter()
            .filter(|&&(_, c)| alike(c))
            .map(|o| o.0)
            .collect();
        let all_can_be = choosable.len() == state.lookalikes(card).len() + 1;
        let sure = all_can_be && choosable.iter().all(|o| o.sure);
        for card in known {
            self.learn(card, None)?;
        }
        Ok(Found::Option(Opt { sure, ..option }))
    }

    // ---- Learning what cards are ----

    fn learn(&mut self, card: Card, id: Option<CardId>) -> Checked {
        self.learn_at(self.game.events().len(), card, id)
    }

    /// Notes that we knew this once so many events had happened.
    fn learn_at(&mut self, events: usize, card: Card, id: Option<CardId>) -> Checked {
        let fact = Fact {
            at: events,
            card,
            id,
        };
        self.game = self.game.learn(fact).map_err(at(self.log.pos()))?;
        Ok(())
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
        if let Some(id) = self.said_id()? {
            self.learn_at(index, shown.card, Some(id))?;
            return Ok(true);
        }
        if shown.seen.by(self.viewer) {
            let event = describe(event);
            return self.fail(format!("the log has to say which card this is: {event}"));
        }
        Ok(false)
    }

    // ---- Checking what happened ----

    /// Checks that an event is what the log says happened, and moves on.
    fn check(&mut self, event: &Event) -> Checked {
        let pos = self.log.pos();
        let said = self.log.peek();
        match (event, said) {
            (Event::Dogma(id), Some(Said::Dogma(dogma))) if card_id(dogma.card) == Ok(*id) => {
                self.log.next();
                self.log.open_dogma(dogma, pos);
                Ok(())
            }
            (Event::DogmaEnd, _) => self.log.close(),
            (Event::Begin(player, Step::Aside), Some(Said::Aside(who, effects)))
                if who.0 == player.seat() =>
            {
                self.log.next();
                self.log.open(effects, pos);
                self.acting.push(*player);
                Ok(())
            }
            (Event::Begin(player, step), _) if *step != Step::Aside => {
                self.log.open_block(*player, *step);
                self.acting.push(*player);
                Ok(())
            }
            (Event::End, _) => {
                self.acting.pop();
                self.log.close()
            }
            (_, Some(said)) if self.is_said(event, said) => {
                self.log.next();
                Ok(())
            }
            // Not worth insisting on.
            (Event::Decline(_), _) => Ok(()),
            (_, Some(said)) => {
                let event = describe(event);
                self.fail(format!("expected \"{event}\", not \"{said}\""))
            }
            (_, None) => self.fail(format!("the log leaves out \"{}\"", describe(event))),
        }
    }

    /// Whether this is the log's way of saying that a simple event happened.
    fn is_said(&self, event: &Event, said: Said) -> bool {
        match (event, said) {
            (Event::Draw(card), Said::Draw(draw)) => {
                is_back(draw.back, card) && draw.identity.is_none_or(|code| is_front(code, card))
            }
            (Event::Move { how, card, .. }, _) => self
                .said_item(*how)
                .is_some_and(|item| is_card(&item, card)),
            (Event::Reveal(card), Said::Card(Verb::Reveal, item)) => is_card(item, card),
            (Event::Special(special, place), _) => {
                let Some((said, verb)) = self.said_special() else {
                    return false;
                };
                let wanted = match place {
                    SpecialPlace::Claimed(_) => Some(Verb::Achieve),
                    SpecialPlace::Junked => Some(Verb::Junk),
                    SpecialPlace::Available => None,
                };
                said == *special && verb == wanted
            }
            (_, Said::Other(kind)) => record::simple(event, Viewer::Full).as_ref() == Some(kind),
            _ => false,
        }
    }

    // ---- Reading the log's next step ----

    /// The card that the log says this is done to next, if it does.
    fn said_item(&self, how: Do) -> Option<Item> {
        match (self.log.peek()?, wording(how)) {
            (Said::Card(verb, item), Wording::Verb(wanted)) if verb == wanted => Some(item.clone()),
            (Said::Transfer(item, place), Wording::TransferTo(wanted))
                if self.is_place(place, wanted) =>
            {
                Some(item.clone())
            }
            (Said::Give(item), Wording::Give) | (Said::Take(item), Wording::Take) => {
                Some(item.clone())
            }
            (Said::Dogma(dogma), Wording::SelfExecute) => Some(Item {
                thing: Thing::Card(dogma.card),
                source: None,
            }),
            _ => None,
        }
    }

    /// The special achievement that the log's next step moves, and the verb. No
    /// verb means it becomes available.
    fn said_special(&self) -> Option<(Special, Option<Verb>)> {
        let (item, verb) = match self.log.peek()? {
            Said::Card(verb, item) => (item, Some(verb)),
            Said::Transfer(item, place) if place.zone == Some(ast::Zone::Available) => (item, None),
            _ => return None,
        };
        match &item.thing {
            Thing::Special(name) => Some((Special::from_name(name)?, verb)),
            _ => None,
        }
    }

    /// The front of the card that the log's next step is about, if it says.
    fn said_id(&self) -> Checked<Option<CardId>> {
        let code = match self.log.peek() {
            Some(Said::Draw(draw)) => draw.identity,
            Some(
                Said::Card(_, item) | Said::Transfer(item, _) | Said::Give(item) | Said::Take(item),
            ) => match item.thing {
                Thing::Card(code) => Some(code),
                _ => None,
            },
            Some(Said::Dogma(dogma)) => Some(dogma.card),
            _ => None,
        };
        code.map(card_id).transpose().map_err(at(self.log.pos()))
    }

    /// Whether a written place means this one. A bare "hand" is the acting
    /// player's, and a bare "p2" leaves the zone to the card.
    fn is_place(&self, written: ast::Place, actual: ast::Place) -> bool {
        let acting = self.acting.last().copied().map(convert::seat);
        written.player.or(acting) == actual.player
            && (written.zone.is_none() || written.zone == actual.zone)
    }

    /// Whether a card is in this place. A bare "hand" is the choosing
    /// player's; shared places can be written bare too.
    fn is_in(&self, card: Card, place: ast::Place, chooser: Player) -> bool {
        let zone = self.game.state().zone_of(card);
        let owner = zone.owner().unwrap_or(chooser);
        let named = place.player.unwrap_or(convert::seat(chooser));
        convert::seat(owner) == named && place.zone.is_none_or(|z| z == convert::zone(zone))
    }
}

fn is_front(code: CardCode, card: &Shown) -> bool {
    card_id(code).ok() == card.id
}

fn is_back(back: Back, card: &Shown) -> bool {
    back.is_base() && back.age == card.card.age()
}

fn is_card(item: &Item, card: &Shown) -> bool {
    match item.thing {
        Thing::Card(code) => is_front(code, card),
        Thing::Hidden(back) => is_back(back, card),
        _ => false,
    }
}

/// How the log should have written an event, for error messages.
fn describe(event: &Event) -> String {
    match event {
        Event::Dogma(id) => format!("x {id}"),
        Event::Begin(player, _) => format!("{player}{{...}}"),
        _ => {
            let kind = record::simple(event, Viewer::Full);
            kind.expect("the rest are simple").to_string()
        }
    }
}
