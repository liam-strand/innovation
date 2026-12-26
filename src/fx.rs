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

use crate::cards::{COUNT, CardDef, CardId, Color, Icon, MAX_AGE};
use crate::event::{Event, Shown, Step};
use crate::rules::{Action, GameOver};
use crate::state::{Card, End, Player, Seen, Special, SpecialPlace, Splay, State, Zone};
use std::ops::RangeInclusive;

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

/// A choice a player has to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub player: Player,
    pub purpose: Purpose,
    /// Never empty.
    pub options: Vec<Opt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Which of the two starting cards to meld.
    Setup,
    /// What to spend an action on.
    Action,
    /// Which card to do this to.
    Card(Do),
    /// Which color to splay this way.
    Splay(Splay),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opt {
    pub choice: Choice,
    /// False if the choice might turn out to be illegal, because it depends on
    /// a card we can't identify. Always true in a game that isn't a replay.
    pub sure: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    /// Take the Draw action.
    Draw,
    /// Take the Dogma action with this top card.
    Dogma(Card),
    /// Take the Achieve action.
    Achieve(Card),
    /// This card: to meld as an action, or for whatever the effect is about.
    Card(Card),
    Color(Color),
    /// Don't do it, or stop doing it.
    Decline,
}

/// What to do with a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Meld,
    Tuck,
    Score,
    Return,
    Junk,
    Achieve,
    Transfer(Place),
}

/// Where a card can be transferred to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Hand(Player),
    Score(Player),
    Board(Player),
}

pub struct Fx<'a> {
    pub(crate) state: State,
    pub(crate) events: Vec<Event>,
    /// The player carrying out the effect ("you" on the card).
    pub(crate) me: Player,
    /// The player who issued the demand ("I" on the card).
    pub(crate) demander: Option<Player>,
    /// Whether a demand of the current dogma has transferred any card.
    pub(crate) demand_transferred: bool,
    /// Whether anything has changed since this was last reset.
    pub(crate) changed: bool,
    action: &'a Action,
    answers_used: usize,
}

impl<'a> Fx<'a> {
    pub(crate) fn new(action: &'a Action) -> Fx<'a> {
        Fx {
            state: action.start,
            events: Vec::new(),
            me: action.start.turn,
            demander: None,
            demand_transferred: false,
            changed: false,
            action,
            answers_used: 0,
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

    /// The cards in the player's hand.
    pub fn hand(&self) -> Candidates {
        self.candidates(self.state.cards(self.me.hand()), true)
    }

    /// The top cards on the player's board.
    pub fn top_cards(&self) -> Candidates {
        self.candidates(self.state.tops(self.me), false)
    }

    /// The standard achievements nobody has claimed.
    pub fn available(&self) -> Candidates {
        self.candidates(self.state.cards(Zone::Available), true)
    }

    fn candidates(&self, cards: impl Iterator<Item = Card>, face_down: bool) -> Candidates {
        let candidate = |card| Candidate {
            card,
            def: self.state.identity(card).map(CardId::def),
            sure: true,
        };
        Candidates {
            cards: cards.map(candidate).collect(),
            face_down,
            private: false,
        }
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
        let mut options = from.options();
        match from.cards[..] {
            [] => return Ok(None),
            [
                Candidate {
                    card, sure: true, ..
                },
            ] => {
                self.put(how, card)?;
                return Ok(Some(card));
            }
            _ => {}
        }
        if !options.iter().any(|o| o.sure) {
            // As far as we can tell, they may have had nothing suitable.
            options.push(Opt {
                choice: Choice::Decline,
                sure: false,
            });
        }
        match self.ask(self.me, Purpose::Card(how), options)? {
            Choice::Card(card) => {
                self.put(how, card)?;
                Ok(Some(card))
            }
            _ => Ok(None),
        }
    }

    /// "You may": like [`Fx::must`], but the player can decline.
    pub fn may(&mut self, how: Do, from: Candidates) -> Flow<Option<Card>> {
        let seen_by = from.eligibility_seen_by(self.me);
        let any = !from.cards.is_empty();
        let card = self.may_quietly(how, from)?;
        if any && card.is_none() {
            self.emit(Event::Decline(seen_by))?;
        }
        Ok(card)
    }

    /// "You may": without a trace if the player declines.
    fn may_quietly(&mut self, how: Do, from: Candidates) -> Flow<Option<Card>> {
        let mut options = from.options();
        if options.is_empty() {
            return Ok(None);
        }
        options.push(Opt {
            choice: Choice::Decline,
            sure: true,
        });
        match self.ask(self.me, Purpose::Card(how), options)? {
            Choice::Card(card) => {
                self.put(how, card)?;
                Ok(Some(card))
            }
            _ => Ok(None),
        }
    }

    /// "You may ... up to `n` cards", one at a time until the player stops.
    pub fn may_up_to(
        &mut self,
        n: usize,
        how: Do,
        from: impl Fn(&Fx) -> Candidates,
    ) -> Flow<Vec<Card>> {
        let mut done = Vec::new();
        done.extend(self.may(how, from(self))?);
        while !done.is_empty() && done.len() < n {
            match self.may_quietly(how, from(self))? {
                Some(card) => done.push(card),
                None => break,
            }
        }
        Ok(done)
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
        let mut done = Vec::new();
        done.extend(self.may(how, from(self))?);
        while !done.is_empty() && done.len() < n {
            match self.must(how, from(self))? {
                Some(card) => done.push(card),
                None => break,
            }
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
            return Err(Stop::Over(GameOver::by_score(&self.state)));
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
        let mut options: Vec<_> = (colors.iter().filter(can))
            .map(|&c| Choice::Color(c))
            .collect();
        if options.is_empty() {
            return Ok(None);
        }
        options.push(Choice::Decline);
        let options = options.into_iter().map(Opt::sure).collect();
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
        match self.action.answers.get(self.answers_used) {
            None => Err(Stop::Decide(Decision {
                player,
                purpose,
                options,
            })),
            Some(&choice) if options.iter().any(|o| o.choice == choice) => {
                self.answers_used += 1;
                Ok(choice)
            }
            Some(choice) => Err(Stop::Illegal(format!("{choice:?} isn't a legal choice"))),
        }
    }

    pub(crate) fn emit(&mut self, event: Event) -> Flow {
        self.changed |= event.is_change();
        self.events.push(event);
        self.learn()
    }

    /// Runs `body` as one step by `player`.
    pub(crate) fn step(
        &mut self,
        player: Player,
        step: Step,
        body: impl FnOnce(&mut Fx) -> Flow,
    ) -> Flow {
        let before = std::mem::replace(&mut self.me, player);
        self.emit(Event::Begin(player, step))?;
        body(self)?;
        self.emit(Event::End)?;
        self.me = before;
        Ok(())
    }

    /// Takes in whatever a log has told us about cards at this point.
    pub(crate) fn learn(&mut self) -> Flow {
        for fact in &self.action.facts {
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

impl Opt {
    pub(crate) fn sure(choice: Choice) -> Opt {
        Opt { choice, sure: true }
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

    pub fn hand(&self) -> Place {
        Place::Hand(self.player)
    }

    pub fn score(&self) -> Place {
        Place::Score(self.player)
    }

    pub fn board(&self) -> Place {
        Place::Board(self.player)
    }
}

#[derive(Clone, Copy)]
struct Candidate {
    card: Card,
    def: Option<&'static CardDef>,
    /// Whether it certainly qualifies.
    sure: bool,
}

/// Cards that an effect could apply to.
pub struct Candidates {
    cards: Vec<Candidate>,
    face_down: bool,
    /// Whether what qualifies depends on the fronts of face-down cards.
    private: bool,
}

impl Candidates {
    /// Those whose printed side passes a test.
    pub fn filter(mut self, test: impl Fn(&CardDef) -> bool) -> Candidates {
        self.cards.retain_mut(|c| match c.def {
            Some(def) => test(def),
            None => {
                c.sure = false;
                true
            }
        });
        self.private |= self.face_down;
        self
    }

    pub fn with(self, icon: Icon) -> Candidates {
        self.filter(|c| c.has(icon))
    }

    pub fn ages(mut self, ages: RangeInclusive<u8>) -> Candidates {
        self.cards.retain(|c| ages.contains(&c.card.age()));
        self
    }

    pub fn highest(self) -> Candidates {
        self.extreme(|a, b| a > b)
    }

    pub fn lowest(self) -> Candidates {
        self.extreme(|a, b| a < b)
    }

    fn extreme(mut self, beats: impl Fn(u8, u8) -> bool) -> Candidates {
        let all = self.cards.clone();
        let beaten_by = |c: &Candidate, sure: bool| {
            (all.iter()).any(|o| o.sure == sure && beats(o.card.age(), c.card.age()))
        };
        self.cards.retain(|c| !beaten_by(c, true));
        for c in &mut self.cards {
            c.sure &= !beaten_by(c, false);
        }
        self
    }

    fn options(&self) -> Vec<Opt> {
        let option = |c: &Candidate| Opt {
            choice: Choice::Card(c.card),
            sure: c.sure,
        };
        self.cards.iter().map(option).collect()
    }

    /// Who can tell that the player could have done this.
    fn eligibility_seen_by(&self, player: Player) -> Seen {
        match self.private {
            true => Seen::player(player),
            false => Seen::EVERYONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cards given as an age and, if we know what the card is, its number.
    fn candidates(cards: &[(u8, Option<u16>)]) -> Candidates {
        let card = |&(age, number): &(u8, Option<u16>)| Candidate {
            card: Card(if age == 1 { 0 } else { 10 * age - 5 }),
            def: number.map(|n| CardId::from_number(n).unwrap().def()),
            sure: true,
        };
        Candidates {
            cards: cards.iter().map(card).collect(),
            face_down: true,
            private: false,
        }
    }

    fn ages(c: Candidates) -> Vec<(u8, bool)> {
        c.cards.iter().map(|c| (c.card.age(), c.sure)).collect()
    }

    #[test]
    fn highest_and_lowest_allow_for_unknown_cards() {
        let hand = || candidates(&[(1, None), (2, Some(16)), (3, None), (3, None)]);
        assert_eq!(ages(hand().highest()), [(3, true), (3, true)]);
        assert_eq!(ages(hand().lowest()), [(1, true)]);
        // Construction has authority. The 3s might too, and would beat it; the
        // 1 can't be the highest either way.
        let highest = hand().with(Icon::Authority).highest();
        assert_eq!(ages(highest), [(2, false), (3, false), (3, false)]);
        let lowest = hand().with(Icon::Authority).lowest();
        assert_eq!(ages(lowest), [(1, false), (2, false)]);
        // It has no prosperity, which leaves the unknown ones.
        let highest = hand().with(Icon::Prosperity).highest();
        assert_eq!(ages(highest), [(1, false), (3, false), (3, false)]);
    }
}
