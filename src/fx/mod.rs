//! The toolkit card effects are written in.
//!
//! An effect is a plain function that calls methods on [`Fx`]. When it needs a
//! player to choose, the method either returns an answer that was already given
//! or stops the whole action (that's what the `?`s are for). Once the player
//! has answered, the action is run again from its start with one more answer.
//! So a game can be paused, copied and continued anywhere, even halfway through
//! a card, and effects never need to know about it.
//!
//! This is the only code that changes the state while an effect is running.

mod candidates;

pub use candidates::Candidates;

use crate::cards::{COUNT, CardDef, CardId, MAX_AGE};
use crate::decision::{Choice, Decision, Opt, Purpose};
use crate::event::{Do, Event, Place, Shown, Step};
use crate::state::{Card, End, Seen, SpecialPlace, State, Zone};
use crate::types::{Color, GameOver, Icon, Player, Reason, Special, Splay};

pub type Flow<T = ()> = Result<T, Stop>;

/// Why an action can't go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A player has to choose first.
    Decide(Decision),
    /// The rules depend on the front of a card that nobody has told us. This
    /// only happens when replaying a log that leaves things out.
    Identify(Card),
    Over(GameOver),
    Illegal(String),
}

/// Something a log tells us about a card's front.
#[derive(Clone, Copy, Debug)]
pub struct Fact {
    /// We learn it once this many events have happened in the action.
    pub at: usize,
    pub card: Card,
    /// `None` means we lost track of which card it is.
    pub id: Option<CardId>,
}

pub struct Fx<'a> {
    pub(crate) state: State,
    pub(crate) events: Vec<Event>,
    /// The player carrying out the effect ("you" on the card).
    pub(crate) me: Player,
    /// Whether a demand of the current dogma has transferred any card.
    pub(crate) demand_transferred: bool,
    /// The player who issued the demand ("I" on the card).
    demander: Option<Player>,
    /// The choices made so far.
    answers: &'a [Choice],
    answers_used: usize,
    facts: &'a [Fact],
}

impl<'a> Fx<'a> {
    pub(crate) fn new(start: State, answers: &'a [Choice], facts: &'a [Fact]) -> Fx<'a> {
        Fx {
            state: start,
            events: Vec::new(),
            me: start.turn(),
            demand_transferred: false,
            demander: None,
            answers,
            answers_used: 0,
            facts,
        }
    }

    // ---- Looking ----

    pub fn me(&self) -> Seat<'_> {
        self.seat(self.me)
    }

    /// The player who issued this demand. Panics outside a demand effect.
    pub fn demander(&self) -> Seat<'_> {
        self.seat(self.demander.expect("only demand effects have a demander"))
    }

    pub fn opponents(&self) -> impl Iterator<Item = Seat<'_>> {
        self.state.others(self.me).map(|p| self.seat(p))
    }

    fn seat(&self, player: Player) -> Seat<'_> {
        Seat {
            state: &self.state,
            player,
        }
    }

    /// The cards in the player's own hand.
    pub fn hand(&self) -> Candidates {
        self.me().hand()
    }

    /// The standard achievements nobody has claimed.
    pub fn available(&self) -> Candidates {
        Candidates::face_down(&self.state, self.state.cards(Zone::Available))
    }

    /// What is printed on a card.
    pub fn def(&self, card: Card) -> Flow<&'static CardDef> {
        let id = self.state.identity(card).ok_or(Stop::Identify(card))?;
        Ok(id.def())
    }

    /// Whether any card was transferred due to this dogma's demand.
    pub fn transferred_by_demand(&self) -> bool {
        self.demand_transferred
    }

    // ---- Choosing cards and doing something with them ----

    /// Does something with one of the cards; the player chooses which. Nothing
    /// happens if there are none.
    pub fn must(&mut self, how: Do, from: Candidates) -> Flow<Option<Card>> {
        if from.is_empty() {
            return Ok(None);
        }
        if let Some(card) = from.only_one() {
            self.put(how, card)?;
            return Ok(Some(card));
        }
        let mut options = from.options();
        if !options.iter().any(|o| o.sure) {
            // As far as we can tell, they may have had nothing suitable.
            options.push(Opt {
                choice: Choice::Decline,
                sure: false,
            });
        }
        self.choose(how, options)
    }

    /// "You may": like [`Fx::must`], but the player can decline.
    pub fn may(&mut self, how: Do, from: Candidates) -> Flow<Option<Card>> {
        let seen_by = from.eligibility_seen_by(self.me);
        let any = !from.is_empty();
        let card = self.may_quietly(how, from)?;
        if any && card.is_none() {
            self.emit(Event::Decline(seen_by))?;
        }
        Ok(card)
    }

    /// "You may": without a trace if the player declines.
    fn may_quietly(&mut self, how: Do, from: Candidates) -> Flow<Option<Card>> {
        if from.is_empty() {
            return Ok(None);
        }
        let mut options = from.options();
        options.push(Opt::sure(Choice::Decline));
        self.choose(how, options)
    }

    /// Lets the player choose, and does it unless they decline.
    fn choose(&mut self, how: Do, options: Vec<Opt>) -> Flow<Option<Card>> {
        let choice = self.ask(self.me, Purpose::Card(how), options)?;
        if let Some(card) = choice.card() {
            self.put(how, card)?;
        }
        Ok(choice.card())
    }

    /// "You may ... up to `n` cards", one at a time until the player stops.
    pub fn may_up_to(
        &mut self,
        n: usize,
        how: Do,
        from: impl Fn(&Fx) -> Candidates,
    ) -> Flow<Vec<Card>> {
        self.may_several(n, how, from, Self::may_quietly)
    }

    /// "You may ... any number of cards".
    pub fn may_any_number(&mut self, how: Do, from: impl Fn(&Fx) -> Candidates) -> Flow<Vec<Card>> {
        self.may_up_to(COUNT, how, from)
    }

    /// "You may ... `n` cards": all or nothing, but as many as possible if
    /// there aren't enough.
    pub fn may_exactly(
        &mut self,
        n: usize,
        how: Do,
        from: impl Fn(&Fx) -> Candidates,
    ) -> Flow<Vec<Card>> {
        self.may_several(n, how, from, Self::must)
    }

    /// The player may decline the first card; `and_then` handles the others.
    fn may_several(
        &mut self,
        n: usize,
        how: Do,
        from: impl Fn(&Fx) -> Candidates,
        and_then: impl Fn(&mut Self, Do, Candidates) -> Flow<Option<Card>>,
    ) -> Flow<Vec<Card>> {
        let mut done = Vec::new();
        let mut next = self.may(how, from(self))?;
        while let Some(card) = next {
            done.push(card);
            if done.len() == n {
                break;
            }
            next = and_then(self, how, from(self))?;
        }
        Ok(done)
    }

    /// Does something with a particular card.
    pub fn put(&mut self, how: Do, card: Card) -> Flow {
        let me = self.me;
        let (to, end) = match how {
            Do::Meld => (Zone::Pile(me, self.def(card)?.color), End::Front),
            Do::Tuck => (Zone::Pile(me, self.def(card)?.color), End::Back),
            Do::Score => (me.score(), End::Back),
            Do::Return => (Zone::Deck(card.age()), End::Back),
            Do::Junk => (Zone::Junk, End::Back),
            Do::Achieve => (Zone::Achievements(me), End::Back),
            Do::Transfer(Place::Hand(p)) => (p.hand(), End::Back),
            Do::Transfer(Place::Score(p)) => (p.score(), End::Back),
            Do::Transfer(Place::Board(p)) => (Zone::Pile(p, self.def(card)?.color), End::Front),
        };
        if matches!(how, Do::Transfer(_)) && self.demander.is_some() {
            self.demand_transferred = true;
        }
        let from = self.state.zone_of(card);
        self.state.move_card(card, to, end);
        let card = self.shown(card);
        self.emit(Event::Move { how, card, from })
    }

    // ---- Drawing ----

    /// Draws from the deck of this age, or the next one that isn't empty.
    pub fn draw(&mut self, age: u8) -> Flow<Card> {
        let top = (age.max(1)..=MAX_AGE).find_map(|a| self.state.first(Zone::Deck(a)));
        let Some(card) = top else {
            return Err(Stop::Over(GameOver {
                winner: self.state.leader_by_score(),
                reason: Reason::Score,
            }));
        };
        self.state.move_card(card, self.me.hand(), End::Back);
        self.emit(Event::Draw(self.shown(card)))?;
        Ok(card)
    }

    /// "Draw and meld", "draw and score" and so on.
    pub fn draw_and(&mut self, how: Do, age: u8) -> Flow<Card> {
        let card = self.draw(age)?;
        self.put(how, card)?;
        Ok(card)
    }

    pub fn draw_and_reveal(&mut self, age: u8) -> Flow<Card> {
        let card = self.draw(age)?;
        self.def(card)?;
        self.state.show(card, Seen::EVERYONE);
        self.emit(Event::Reveal(self.shown(card)))?;
        Ok(card)
    }

    // ---- Splaying and special achievements ----

    /// "You may splay" one of these colors. Colors that can't be splayed that
    /// way aren't offered.
    pub fn may_splay(&mut self, colors: &[Color], splay: Splay) -> Flow<Option<Color>> {
        let can = |c: &&Color| self.state.can_splay(self.me, **c, splay);
        let option = |&c: &Color| Opt::sure(Choice::Color(c));
        let mut options: Vec<Opt> = colors.iter().filter(can).map(option).collect();
        if options.is_empty() {
            return Ok(None);
        }
        options.push(Opt::sure(Choice::Decline));
        match self.ask(self.me, Purpose::Splay(splay), options)? {
            Choice::Color(color) => {
                self.state.set_splay(self.me, color, Some(splay));
                self.emit(Event::Splay(color, splay))?;
                Ok(Some(color))
            }
            _ => {
                self.emit(Event::Decline(Seen::EVERYONE))?;
                Ok(None)
            }
        }
    }

    /// Claims a special achievement if it is available.
    pub fn claim(&mut self, special: Special) -> Flow {
        if self.state.special(special) == SpecialPlace::Available {
            let place = SpecialPlace::Claimed(self.me);
            self.state.set_special(special, place);
            self.emit(Event::Claim(special))?;
        }
        Ok(())
    }

    // ---- Used by the rules ----

    pub(crate) fn ask(
        &mut self,
        player: Player,
        purpose: Purpose,
        options: Vec<Opt>,
    ) -> Flow<Choice> {
        let decision = Decision {
            player,
            purpose,
            options,
        };
        let Some(&choice) = self.answers.get(self.answers_used) else {
            return Err(Stop::Decide(decision));
        };
        if decision.option(choice).is_none() {
            return Err(Stop::Illegal(format!("{choice:?} isn't a legal choice")));
        }
        self.answers_used += 1;
        Ok(choice)
    }

    pub(crate) fn emit(&mut self, event: Event) -> Flow {
        self.events.push(event);
        self.learn()
    }

    /// Runs `body` as one step by `player`. A demand is issued by whoever was
    /// acting before. Returns whether the step changed anything.
    pub(crate) fn step(
        &mut self,
        player: Player,
        step: Step,
        body: impl FnOnce(&mut Fx) -> Flow,
    ) -> Flow<bool> {
        let (me, demander) = (self.me, self.demander);
        let begin = self.events.len();
        if let Step::Demand(_) = step {
            self.demander = Some(me);
        }
        self.me = player;
        self.emit(Event::Begin(player, step))?;
        body(self)?;
        self.emit(Event::End)?;
        (self.me, self.demander) = (me, demander);
        Ok(self.events[begin..].iter().any(Event::is_change))
    }

    /// Takes in whatever a log has told us about cards at this point.
    pub(crate) fn learn(&mut self) -> Flow {
        for fact in self.facts {
            if fact.at != self.events.len() {
                continue;
            }
            if let Some(id) = fact.id {
                if id.def().age != fact.card.age() {
                    return Err(Stop::Illegal(format!(
                        "{id:?} is an age {}, but this card is an age {}",
                        id.def().age,
                        fact.card.age()
                    )));
                }
                if let Some(other) = self.state.find(id).filter(|&c| c != fact.card) {
                    return Err(Stop::Illegal(format!(
                        "{id:?} can't be here: it's in {}",
                        describe(self.state.zone_of(other))
                    )));
                }
            }
            self.state.set_identity(fact.card, fact.id);
        }
        Ok(())
    }

    fn shown(&self, card: Card) -> Shown {
        Shown {
            card,
            id: self.state.identity(card),
            seen: self.state.seen(card),
        }
    }
}

fn describe(zone: Zone) -> String {
    match zone {
        Zone::Deck(age) => format!("the age {age} deck"),
        Zone::Available => "the available achievements".into(),
        Zone::Junk => "the junk".into(),
        Zone::Hand(p) => format!("{p}'s hand"),
        Zone::Score(p) => format!("{p}'s score pile"),
        Zone::Achievements(p) => format!("{p}'s achievements"),
        Zone::Pile(p, _) => format!("{p}'s board"),
    }
}

/// A player, as effects see them.
#[derive(Clone, Copy)]
pub struct Seat<'a> {
    state: &'a State,
    player: Player,
}

impl Seat<'_> {
    pub fn icons(&self, icon: Icon) -> usize {
        self.state.icons(self.player, icon)
    }

    /// The colors on their board.
    pub fn colors(&self) -> Vec<Color> {
        self.state.colors(self.player)
    }

    pub fn pile_len(&self, color: Color) -> usize {
        self.state.len(Zone::Pile(self.player, color))
    }

    /// The cards in their hand.
    pub fn hand(&self) -> Candidates {
        Candidates::face_down(self.state, self.state.cards(self.player.hand()))
    }

    /// The top cards on their board.
    pub fn top_cards(&self) -> Candidates {
        Candidates::face_up(self.state, self.state.tops(self.player))
    }

    // Places to transfer a card to.

    pub fn to_hand(self) -> Place {
        Place::Hand(self.player)
    }

    pub fn to_score(self) -> Place {
        Place::Score(self.player)
    }

    pub fn to_board(self) -> Place {
        Place::Board(self.player)
    }
}
