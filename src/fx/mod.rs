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
    /// The player carrying out the effect is out of the game. Their part of it
    /// ends, but the action goes on.
    Lost,
    /// A card said that the Dogma action is complete.
    DogmaComplete,
}

/// Something a log tells us about a card's front.
#[derive(Clone, Copy, Debug)]
pub struct Fact {
    /// We learn it once this many events have happened in the action.
    pub at: usize,
    pub card: Card,
    /// `None` means we lost track of which card it is, due to the choice made
    /// at that point.
    pub id: Option<CardId>,
}

/// Something that was done with a card.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Done {
    pub how: Do,
    pub by: Player,
    pub in_demand: bool,
}

/// One side of an exchange: which cards, at most how many, and where they go.
pub struct Side<'f> {
    pub cards: &'f dyn Fn(&Fx) -> Candidates,
    pub count: usize,
    pub to: Place,
}

/// For taking however many cards there are.
pub const ALL: usize = COUNT;

pub struct Fx<'a> {
    pub(crate) state: State,
    pub(crate) events: Vec<Event>,
    /// The player carrying out the effect ("you" on the card).
    pub(crate) me: Player,
    /// The player who issued the demand ("I" on the card).
    demander: Option<Player>,
    /// How many events came before the current dogma.
    dogma_start: usize,
    /// Whether we're carrying out a card because another one said so.
    self_executing: bool,
    /// What still has to be closed, innermost last: `End`s and `DogmaEnd`s.
    open: Vec<Event>,
    /// The choices made so far.
    answers: &'a [Choice],
    answers_used: usize,
    facts: &'a [Fact],
}

// Some of the tools are for cards that aren't written yet.
#[allow(dead_code)]
impl<'a> Fx<'a> {
    pub(crate) fn new(start: State, answers: &'a [Choice], facts: &'a [Fact]) -> Fx<'a> {
        Fx {
            state: start,
            events: Vec::new(),
            me: start.turn(),
            demander: None,
            dogma_start: 0,
            self_executing: false,
            open: Vec::new(),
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

    /// Everyone still in the game, clockwise from the acting player.
    pub fn everyone(&self) -> impl Iterator<Item = Seat<'_>> {
        [self.me()].into_iter().chain(self.opponents())
    }

    /// The only player with the highest number, unless there's a tie.
    pub fn single_most(&self, number: impl Fn(Seat) -> i64) -> Option<Player> {
        let best = self.everyone().map(&number).max()?;
        let mut leaders = self.everyone().filter(|&p| number(p) == best);
        let first = leaders.next()?;
        leaders.next().is_none().then_some(first.player)
    }

    /// The card with this name, if it's a top card on any board.
    pub fn top_card_named(&self, name: &str) -> Option<Card> {
        let mut tops = self.everyone().flat_map(|p| self.state.tops(p.player));
        tops.find(|&c| self.state.board_identity(c).def().name == name)
    }

    pub fn seat(&self, player: Player) -> Seat<'_> {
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

    /// These particular cards.
    pub fn these(&self, cards: &[Card]) -> Candidates {
        let face_up = |&c: &Card| matches!(self.state.zone_of(c), Zone::Pile(..));
        match cards.iter().all(face_up) {
            true => Candidates::face_up(&self.state, cards.iter().copied()),
            false => Candidates::face_down(&self.state, cards.iter().copied()),
        }
    }

    /// What is printed on a card.
    pub fn def(&self, card: Card) -> Flow<&'static CardDef> {
        let id = self.state.identity(card).ok_or(Stop::Identify(card))?;
        Ok(id.def())
    }

    /// What has been done with cards since this dogma began.
    pub fn done_so_far(&self) -> Vec<Done> {
        self.done_since(self.dogma_start, |_| true)
    }

    /// What has been done due to this card during the whole action, however
    /// often its dogma has been executed.
    pub fn done_this_action_by(&self, card: CardId) -> Vec<Done> {
        self.done_since(0, |dogma| dogma == card)
    }

    fn done_since(&self, start: usize, due_to: impl Fn(CardId) -> bool) -> Vec<Done> {
        let mut done = Vec::new();
        // The cards whose dogmas are running, innermost last.
        let mut dogmas = Vec::new();
        // Who has been acting, and whether they were subject to a demand.
        let mut acting: Vec<(Player, bool)> = Vec::new();
        for event in &self.events[start..] {
            match *event {
                Event::Dogma(card) => dogmas.push(card),
                Event::DogmaEnd => {
                    dogmas.pop();
                }
                Event::Begin(player, step) => {
                    let outer = acting.last().is_some_and(|&(_, demand)| demand);
                    acting.push((player, outer || matches!(step, Step::Demand(_))));
                }
                Event::End => {
                    acting.pop();
                }
                Event::Move { how, .. } if dogmas.last().is_some_and(|&d| due_to(d)) => {
                    let &(by, in_demand) = acting.last().expect("cards move during steps");
                    done.push(Done { how, by, in_demand });
                }
                _ => {}
            }
        }
        done
    }

    /// Whether any card was transferred due to this dogma's demand.
    pub fn transferred_by_demand(&self) -> bool {
        let transferred = |d: &Done| d.in_demand && matches!(d.how, Do::Transfer(_));
        self.done_so_far().iter().any(transferred)
    }

    // ---- Choosing cards and doing something with them ----

    /// Does something with one of the cards; the player chooses which. Nothing
    /// happens if there are none.
    pub fn must(&mut self, how: Do, from: Candidates) -> Flow<Option<Card>> {
        self.must_in_order(how, from, false)
    }

    fn must_in_order(&mut self, how: Do, from: Candidates, any_order: bool) -> Flow<Option<Card>> {
        if from.is_empty() {
            return Ok(None);
        }
        if how == Do::SelfExecute {
            // The achievement comes before the choice of card.
            self.chain_rule()?;
        }
        if let Some(card) = from.only_one() {
            self.carry_out(how, card)?;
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
        let card = self.choose(how, options, any_order)?;
        if let Some(card) = card {
            self.carry_out(how, card)?;
        }
        Ok(card)
    }

    /// Does something with `n` cards, or with as many as there are, one at a
    /// time. Each time, `from` says what there is to choose from; cards that
    /// were already used are left out.
    pub fn must_several(
        &mut self,
        n: usize,
        how: Do,
        from: impl Fn(&Fx) -> Candidates,
    ) -> Flow<Vec<Card>> {
        let mut done = Vec::new();
        while done.len() < n {
            let left = from(self).except(&done);
            let takes_all = left.count() <= n - done.len();
            let any_order = takes_all && left.order_is_irrelevant(how);
            match self.must_in_order(how, left, any_order)? {
                Some(card) => done.push(card),
                None => break,
            }
        }
        Ok(done)
    }

    /// Does something with all of these cards.
    pub fn all(&mut self, how: Do, from: impl Fn(&Fx) -> Candidates) -> Flow<Vec<Card>> {
        self.must_several(ALL, how, from)
    }

    /// "You may ... all": all or nothing.
    pub fn may_all(&mut self, how: Do, from: impl Fn(&Fx) -> Candidates) -> Flow<Vec<Card>> {
        if from(self).is_empty() || !self.may_do()? {
            return Ok(Vec::new());
        }
        self.all(how, from)
    }

    /// Swaps cards. Returns whether there were any on either side. What `cards`
    /// says is asked again after each card, so to exchange all the highest
    /// cards, work out their age beforehand.
    pub fn exchange(&mut self, mine: Side, theirs: Side) -> Flow<bool> {
        let given = self.must_several(mine.count, Do::Give(mine.to), mine.cards)?;
        // The cards that just arrived aren't part of the other side.
        let others = |fx: &Fx| (theirs.cards)(fx).except(&given);
        let taken = self.must_several(theirs.count, Do::Take(theirs.to), others)?;
        Ok(!given.is_empty() || !taken.is_empty())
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
        let card = self.choose(how, options, false)?;
        if let Some(card) = card {
            self.put(how, card)?;
        }
        Ok(card)
    }

    /// Lets the player choose a card, or decline if that is an option.
    fn choose(&mut self, how: Do, options: Vec<Opt>, any_order: bool) -> Flow<Option<Card>> {
        let choice = self.decide(Decision {
            player: self.me,
            purpose: Purpose::Card(how),
            options,
            any_order,
        })?;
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
        if how == Do::SelfExecute {
            self.chain_rule()?;
        }
        self.carry_out(how, card)
    }

    fn carry_out(&mut self, how: Do, card: Card) -> Flow {
        let me = self.me;
        let (to, end) = match how {
            Do::Meld => (Zone::Pile(me, self.def(card)?.color), End::Front),
            Do::Tuck => (Zone::Pile(me, self.def(card)?.color), End::Back),
            Do::Score => (me.score(), End::Back),
            Do::Return => (Zone::Deck(card.age()), End::Back),
            Do::Junk => (Zone::Junk, End::Back),
            Do::Achieve => (Zone::Achievements(me), End::Back),
            Do::Transfer(place) | Do::Give(place) | Do::Take(place) => match place {
                Place::Hand(p) => (p.hand(), End::Back),
                Place::Score(p) => (p.score(), End::Back),
                Place::Board(p) => (Zone::Pile(p, self.def(card)?.color), End::Front),
            },
            Do::Reveal => return self.reveal(card),
            Do::SelfExecute => return self.self_execute(card),
        };
        let from = self.state.zone_of(card);
        self.state.move_card(card, to, end);
        let card = self.shown(card);
        self.emit(Event::Move { how, card, from })
    }

    fn reveal(&mut self, card: Card) -> Flow {
        self.def(card)?;
        self.state.show(card, Seen::EVERYONE);
        self.emit(Event::Reveal(self.shown(card)))
    }

    /// Whoever is about to self-execute a card while already doing so first
    /// draws and achieves an 11 (rulebook p 17).
    fn chain_rule(&mut self) -> Flow {
        if self.self_executing {
            self.draw_and(Do::Achieve, MAX_AGE)?;
        }
        Ok(())
    }

    /// Carries out the card's non-demand effects, without sharing.
    fn self_execute(&mut self, card: Card) -> Flow {
        let def = self.def(card)?;
        let before = (self.dogma_start, self.self_executing);
        self.self_executing = true;
        self.begin_dogma(def.id())?;
        for (number, effect) in (1..).zip(def.effects) {
            // Until every card is written, those that aren't do nothing.
            if let Some(run) = effect.run()
                && !effect.is_demand()
            {
                self.step(self.me, Step::Normal(number), run)?;
            }
        }
        self.close()?;
        (self.dogma_start, self.self_executing) = before;
        Ok(())
    }

    /// Junks all cards in a deck. Returns whether there were any.
    pub fn junk_deck(&mut self, age: u8) -> Flow<bool> {
        let deck = Zone::Deck(age);
        if self.state.len(deck) == 0 {
            return Ok(false);
        }
        while let Some(card) = self.state.first(deck) {
            self.state.move_card(card, Zone::Junk, End::Back);
        }
        self.emit(Event::JunkDeck(age))?;
        Ok(true)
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

    /// "Draw and meld", "draw and reveal" and so on.
    pub fn draw_and(&mut self, how: Do, age: u8) -> Flow<Card> {
        let card = self.draw(age)?;
        self.put(how, card)?;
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
                self.splay(color, splay)?;
                Ok(Some(color))
            }
            _ => {
                self.emit(Event::Decline(Seen::EVERYONE))?;
                Ok(None)
            }
        }
    }

    /// Splays one of the player's colors. Returns whether that changed anything.
    pub fn splay(&mut self, color: Color, splay: Splay) -> Flow<bool> {
        let can = self.state.can_splay(self.me, color, splay);
        if can {
            self.state.set_splay(self.me, color, Some(splay));
            self.emit(Event::Splay(color, Some(splay)))?;
        }
        Ok(can)
    }

    /// Returns whether the color was splayed.
    pub fn unsplay(&mut self, color: Color) -> Flow<bool> {
        let splayed = self.state.splay(self.me, color).is_some();
        if splayed {
            self.state.set_splay(self.me, color, None);
            self.emit(Event::Splay(color, None))?;
        }
        Ok(splayed)
    }

    /// Where a special achievement is.
    pub fn special(&self, special: Special) -> SpecialPlace {
        self.state.special(special)
    }

    /// Claims a special achievement if it is available.
    pub fn claim(&mut self, special: Special) -> Flow {
        if self.special(special) == SpecialPlace::Available {
            self.move_special(special, SpecialPlace::Claimed(self.me))?;
        }
        Ok(())
    }

    pub fn move_special(&mut self, special: Special, to: SpecialPlace) -> Flow {
        self.state.set_special(special, to);
        self.emit(Event::Special(special, to))
    }

    /// "You may junk an available special achievement, or make one in the junk
    /// available."
    pub fn may_junk_or_restore_special(&mut self) -> Flow<Option<Special>> {
        let place = |fx: &Fx, s| match fx.special(s) {
            SpecialPlace::Available => Some(SpecialPlace::Junked),
            SpecialPlace::Junked => Some(SpecialPlace::Available),
            SpecialPlace::Claimed(_) => None,
        };
        let movable = Special::ALL
            .into_iter()
            .filter(|&s| place(self, s).is_some());
        let choices = movable.map(Choice::Special).collect();
        let Some(Choice::Special(special)) = self.may_choose(Purpose::Special, choices)? else {
            return Ok(None);
        };
        let to = place(self, special).expect("only movable ones are offered");
        self.move_special(special, to)?;
        Ok(Some(special))
    }

    // ---- Choosing other things ----

    /// "You may", where what comes next isn't a choice of card, color and so
    /// on. Only ask if it would change anything.
    pub fn may_do(&mut self) -> Flow<bool> {
        let choice = self.may_choose(Purpose::May, vec![Choice::Yes])?;
        Ok(choice.is_some())
    }

    /// Chooses one of these values of card. Panics if there are none.
    pub fn choose_value(&mut self, values: impl IntoIterator<Item = u8>) -> Flow<u8> {
        let choices = values.into_iter().map(Choice::Number).collect();
        let choice = self.must_choose(Purpose::Value, choices)?;
        self.number(choice)
    }

    /// "Choose to either ..., or ...": the number of the alternative, counting
    /// from 1.
    pub fn may_choose_alternative(&mut self, count: u8) -> Flow<Option<u8>> {
        let choices = (1..=count).map(Choice::Number).collect();
        let choice = self.may_choose(Purpose::Alternative, choices)?;
        choice.map(|c| self.number(c)).transpose()
    }

    fn number(&self, choice: Choice) -> Flow<u8> {
        match choice {
            Choice::Number(n) => Ok(n),
            other => unreachable!("{other:?} isn't a number"),
        }
    }

    /// Chooses one of these colors, if there are any.
    pub fn choose_color(&mut self, colors: &[Color]) -> Flow<Option<Color>> {
        if colors.is_empty() {
            return Ok(None);
        }
        let choices = colors.iter().copied().map(Choice::Color).collect();
        match self.must_choose(Purpose::Color, choices)? {
            Choice::Color(color) => Ok(Some(color)),
            other => unreachable!("{other:?} isn't a color"),
        }
    }

    pub fn may_choose_color(&mut self, colors: &[Color]) -> Flow<Option<Color>> {
        let choices = colors.iter().copied().map(Choice::Color).collect();
        match self.may_choose(Purpose::Color, choices)? {
            Some(Choice::Color(color)) => Ok(Some(color)),
            _ => Ok(None),
        }
    }

    /// Chooses one of these players, if there are any.
    pub fn choose_player(&mut self, players: &[Player]) -> Flow<Option<Player>> {
        if players.is_empty() {
            return Ok(None);
        }
        let choices = players.iter().copied().map(Choice::Player).collect();
        match self.must_choose(Purpose::Player, choices)? {
            Choice::Player(player) => Ok(Some(player)),
            other => unreachable!("{other:?} isn't a player"),
        }
    }

    /// Chooses one of these icons. Panics if there are none.
    pub fn choose_icon(&mut self, icons: &[Icon]) -> Flow<Icon> {
        let choices = icons.iter().copied().map(Choice::Icon).collect();
        match self.must_choose(Purpose::Icon, choices)? {
            Choice::Icon(icon) => Ok(icon),
            other => unreachable!("{other:?} isn't an icon"),
        }
    }

    fn must_choose(&mut self, purpose: Purpose, choices: Vec<Choice>) -> Flow<Choice> {
        let choice = match choices[..] {
            [] => panic!("nothing to choose from"),
            [only] => only,
            _ => {
                let options = choices.into_iter().map(Opt::sure).collect();
                self.ask(self.me, purpose, options)?
            }
        };
        self.emit(Event::Choose(choice))?;
        Ok(choice)
    }

    fn may_choose(&mut self, purpose: Purpose, choices: Vec<Choice>) -> Flow<Option<Choice>> {
        if choices.is_empty() {
            return Ok(None);
        }
        let choices = choices.into_iter().chain([Choice::Decline]);
        let options = choices.map(Opt::sure).collect();
        let choice = self.ask(self.me, purpose, options)?;
        if choice == Choice::Decline {
            self.emit(Event::Decline(Seen::EVERYONE))?;
            return Ok(None);
        }
        // For a special achievement, moving it shows the choice.
        if purpose != Purpose::Special {
            self.emit(Event::Choose(choice))?;
        }
        Ok(Some(choice))
    }

    /// Lets the player who issued the demand do something, such as making the
    /// choice in "a value of my choice". Meanwhile, they're the acting player.
    pub fn as_demander<T>(&mut self, body: impl FnOnce(&mut Fx) -> Flow<T>) -> Flow<T> {
        let demander = self.demander().player;
        self.step(demander, Step::Aside, body)
    }

    // ---- Ending the game ----

    pub fn win(&self, winner: Player) -> Flow {
        Err(Stop::Over(GameOver {
            winner: Some(winner),
            reason: Reason::Effect,
        }))
    }

    /// The acting player loses, and is out of the game.
    pub fn lose(&mut self) -> Flow {
        self.state.eliminate(self.me);
        Err(match self.state.last_one_left() {
            Some(over) => Stop::Over(over),
            None => Stop::Lost,
        })
    }

    /// "The Dogma action is complete": nothing else on the card happens.
    pub fn complete_dogma(&self) -> Flow {
        Err(Stop::DogmaComplete)
    }

    // ---- Used by the rules ----

    pub(crate) fn ask(
        &mut self,
        player: Player,
        purpose: Purpose,
        options: Vec<Opt>,
    ) -> Flow<Choice> {
        self.decide(Decision {
            player,
            purpose,
            options,
            any_order: false,
        })
    }

    fn decide(&mut self, decision: Decision) -> Flow<Choice> {
        let Some(&choice) = self.answers.get(self.answers_used) else {
            return Err(Stop::Decide(decision));
        };
        if decision.option(choice).is_none() {
            return Err(Stop::Illegal(format!("{choice:?} isn't a legal choice")));
        }
        self.answers_used += 1;
        for fact in self.facts_now().filter(|f| f.id.is_none()) {
            self.state.set_identity(fact.card, None);
        }
        Ok(choice)
    }

    pub(crate) fn emit(&mut self, event: Event) -> Flow {
        self.events.push(event);
        self.learn()
    }

    pub(crate) fn begin_dogma(&mut self, id: CardId) -> Flow {
        self.dogma_start = self.events.len();
        self.open.push(Event::DogmaEnd);
        self.emit(Event::Dogma(id))
    }

    /// Ends the innermost step or dogma.
    pub(crate) fn close(&mut self) -> Flow {
        let end = self.open.pop().expect("something is open");
        self.emit(end)
    }

    /// Runs `body` as one step by `player`. A demand is issued by whoever was
    /// acting before.
    pub(crate) fn step<T>(
        &mut self,
        player: Player,
        step: Step,
        body: impl FnOnce(&mut Fx) -> Flow<T>,
    ) -> Flow<T> {
        let before = (self.me, self.demander);
        if let Step::Demand(_) = step {
            self.demander = Some(self.me);
        }
        self.me = player;
        self.open.push(Event::End);
        self.emit(Event::Begin(player, step))?;
        let result = body(self)?;
        self.close()?;
        (self.me, self.demander) = before;
        Ok(result)
    }

    /// Runs `body`. If it stops for this reason, closes whatever it left open
    /// and carries on.
    pub(crate) fn catch(&mut self, stop: Stop, body: impl FnOnce(&mut Fx) -> Flow) -> Flow {
        let depth = self.open.len();
        let players = (self.me, self.demander);
        let dogma = (self.dogma_start, self.self_executing);
        match body(self) {
            Err(why) if why == stop => {
                while self.open.len() > depth {
                    self.close()?;
                }
                (self.me, self.demander) = players;
                (self.dogma_start, self.self_executing) = dogma;
                Ok(())
            }
            result => result,
        }
    }

    /// Takes in whatever a log has told us about cards at this point.
    pub(crate) fn learn(&mut self) -> Flow {
        for fact in self.facts_now() {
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
                self.state.set_identity(fact.card, fact.id);
            }
        }
        Ok(())
    }

    fn facts_now(&self) -> impl Iterator<Item = &'a Fact> + use<'a> {
        let now = self.events.len();
        self.facts.iter().filter(move |fact| fact.at == now)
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

#[allow(dead_code)]
impl Seat<'_> {
    pub fn player(&self) -> Player {
        self.player
    }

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

    /// The cards in their score pile.
    pub fn score_pile(&self) -> Candidates {
        Candidates::face_down(self.state, self.state.cards(self.player.score()))
    }

    /// The cards of one color on their board, top card first.
    pub fn pile(&self, color: Color) -> Candidates {
        let cards = self.state.cards(Zone::Pile(self.player, color));
        Candidates::face_up(self.state, cards)
    }

    pub fn top(&self, color: Color) -> Option<Card> {
        self.state.top(self.player, color)
    }

    pub fn bottom(&self, color: Color) -> Option<Card> {
        self.state.bottom(self.player, color)
    }

    /// The value of their highest top card, or 0 without any.
    pub fn highest_top(&self) -> u8 {
        self.state.highest_top(self.player)
    }

    pub fn splay(&self, color: Color) -> Option<Splay> {
        self.state.splay(self.player, color)
    }

    /// The colors they have splayed, any way.
    pub fn splayed_colors(&self) -> Vec<Color> {
        let splayed = |&c: &Color| self.splay(c).is_some();
        Color::ALL.into_iter().filter(splayed).collect()
    }

    /// The colors on their board with at least one of this icon visible.
    pub fn colors_with(&self, icon: Icon) -> Vec<Color> {
        let has = |&c: &Color| self.state.pile_icon_counts(self.player, c)[icon as usize] > 0;
        Color::ALL.into_iter().filter(has).collect()
    }

    /// Their score.
    pub fn points(&self) -> u32 {
        self.state.score(self.player)
    }

    /// How many achievements they have, special ones included.
    pub fn achievements(&self) -> usize {
        self.state.achievements(self.player)
    }

    /// The standard achievements they have.
    pub fn standard_achievements(&self) -> Candidates {
        let cards = self.state.cards(Zone::Achievements(self.player));
        Candidates::face_down(self.state, cards)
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
