//! What one player can see of a game.
//!
//! This is all a bot ever gets. Face-down cards appear only as their age,
//! unless the player has seen the front and still knows where it went.

use crate::cards::{CardId, MAX_AGE};
use crate::decision::{Choice, Purpose};
use crate::game::Game;
use crate::state::{Card, SpecialPlace, Zone};
use crate::types::{Color, Icon, Player, Special, Splay, Viewer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub viewer: Viewer,
    pub round: u32,
    /// Who took the first turn. Each round starts with them.
    pub first: Player,
    /// Whose turn it is.
    pub turn: Player,
    pub actions_left: u8,
    /// In seat order.
    pub players: Vec<PlayerView>,
    /// How many cards are left in the decks of age 1, 2 and so on.
    pub decks: [usize; MAX_AGE as usize],
    /// The ages of the standard achievements nobody has claimed.
    pub available: Vec<u8>,
    pub available_specials: Vec<Special>,
    pub junk: Vec<Front>,
    pub junked_specials: Vec<Special>,
    /// The player who has to choose next.
    pub to_choose: Option<Player>,
    /// What there is to choose from, if it's up to the viewer.
    pub decision: Option<DecisionView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerView {
    pub player: Player,
    pub has_lost: bool,
    /// By age, known cards first.
    pub hand: Vec<Front>,
    /// By age, known cards first.
    pub score_pile: Vec<Front>,
    pub score: u32,
    /// The ages of their standard achievements.
    pub achievements: Vec<u8>,
    pub specials: Vec<Special>,
    pub board: Vec<PileView>,
    /// How many of each icon are visible, in the order of [`Icon::ALL`].
    pub icons: [usize; Icon::ALL.len()],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PileView {
    pub color: Color,
    pub splay: Option<Splay>,
    /// Top card first.
    pub cards: Vec<CardId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    Known(CardId),
    /// Only the age can be seen.
    Hidden(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionView {
    pub purpose: Purpose,
    /// Answer with an index into this list.
    pub options: Vec<OptionView>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionView {
    Draw,
    Dogma(CardId),
    /// Claim the available achievement of this age.
    Achieve(u8),
    Card(Front),
    Color(Color),
    /// A value, or the number of an alternative.
    Number(u8),
    Player(Player),
    Icon(Icon),
    Special(Special),
    Yes,
    /// Don't do it, or stop doing it.
    Decline,
}

impl Front {
    pub fn age(self) -> u8 {
        match self {
            Front::Known(id) => id.def().age,
            Front::Hidden(age) => age,
        }
    }
}

impl Game {
    pub fn view(&self, viewer: Viewer) -> View {
        let state = self.state();
        let front = |card: Card| match state.identity_seen_by(card, viewer) {
            Some(id) => Front::Known(id),
            None => Front::Hidden(card.age()),
        };
        // Sorted, so that the order doesn't give away which card moved.
        let fronts = |zone: Zone| {
            let mut fronts: Vec<Front> = state.cards(zone).map(front).collect();
            fronts.sort_by_key(|f| match f {
                Front::Known(id) => (f.age(), id.0),
                Front::Hidden(age) => (*age, u8::MAX),
            });
            fronts
        };
        let ages = |zone: Zone| {
            let mut ages: Vec<u8> = state.cards(zone).map(Card::age).collect();
            ages.sort();
            ages
        };
        let specials = |place: SpecialPlace| {
            let all = Special::ALL.into_iter();
            all.filter(|&s| state.special(s) == place).collect()
        };
        let pile = |player: Player, color: Color| PileView {
            color,
            splay: state.splay(player, color),
            cards: (state.cards(Zone::Pile(player, color)))
                .map(|c| state.board_identity(c))
                .collect(),
        };
        let player = |player: Player| PlayerView {
            player,
            has_lost: state.has_lost(player),
            hand: fronts(player.hand()),
            score_pile: fronts(player.score()),
            score: state.score(player),
            achievements: ages(Zone::Achievements(player)),
            specials: specials(SpecialPlace::Claimed(player)),
            board: (state.colors(player).into_iter())
                .map(|c| pile(player, c))
                .collect(),
            icons: state.icon_counts(player),
        };
        let option = |choice: Choice| match choice {
            Choice::Draw => OptionView::Draw,
            Choice::Dogma(card) => OptionView::Dogma(state.board_identity(card)),
            Choice::Achieve(card) => OptionView::Achieve(card.age()),
            Choice::Card(card) => OptionView::Card(front(card)),
            Choice::Color(color) => OptionView::Color(color),
            Choice::Number(n) => OptionView::Number(n),
            Choice::Player(player) => OptionView::Player(player),
            Choice::Icon(icon) => OptionView::Icon(icon),
            Choice::Special(special) => OptionView::Special(special),
            Choice::Yes => OptionView::Yes,
            Choice::Decline => OptionView::Decline,
        };
        let decision = self.decision();
        let mine = decision.filter(|d| viewer.includes(d.player));
        View {
            viewer,
            round: state.round(),
            first: state.first,
            turn: state.turn(),
            actions_left: state.actions_left(),
            players: (0..state.player_count())
                .map(|i| player(Player(i)))
                .collect(),
            decks: std::array::from_fn(|i| state.len(Zone::Deck(i as u8 + 1))),
            available: ages(Zone::Available),
            available_specials: specials(SpecialPlace::Available),
            junk: fronts(Zone::Junk),
            junked_specials: specials(SpecialPlace::Junked),
            to_choose: decision.map(|d| d.player),
            decision: mine.map(|d| DecisionView {
                purpose: d.purpose,
                options: d.options.iter().map(|o| option(o.choice)).collect(),
            }),
        }
    }
}
