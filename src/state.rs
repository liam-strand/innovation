//! Where every card is, and what each player knows about it.
//!
//! The state tracks 115 physical cards ([`Card`]). A card's back, and so its
//! age, is always known. Its front may not be: when replaying a log that hides
//! information, a card stays unidentified until the log says what it is.
//!
//! The whole state is a flat block of bytes, so copying a game is cheap.

use crate::cards::{COUNT, CardId, Color, Icon, MAX_AGE};
use crate::rng::Rng;
use std::fmt;

pub const MAX_PLAYERS: usize = 3;

/// A seat at the table. `Player(0)` is p1.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Player(pub(crate) u8);

impl Player {
    pub fn from_seat(seat: u8) -> Option<Player> {
        (1..=MAX_PLAYERS as u8)
            .contains(&seat)
            .then(|| Player(seat - 1))
    }

    /// The seat number, starting from 1.
    pub fn seat(self) -> u8 {
        self.0 + 1
    }

    pub(crate) fn hand(self) -> Zone {
        Zone::Hand(self)
    }

    pub(crate) fn score(self) -> Zone {
        Zone::Score(self)
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "p{}", self.seat())
    }
}

impl fmt::Debug for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}

/// One physical card. Which number a card gets carries no meaning, except that
/// it fixes the age.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card(pub(crate) u8);

impl Card {
    pub fn age(self) -> u8 {
        CardId(self.0).def().age
    }
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "card#{} (age {})", self.0, self.age())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Drawn from the front, returned to the back.
    Deck(u8),
    /// The standard achievements nobody has claimed.
    Available,
    Junk,
    Hand(Player),
    Score(Player),
    Achievements(Player),
    /// One color of a board, top card first.
    Pile(Player, Color),
}

const SHARED_ZONES: usize = MAX_AGE as usize + 2;
const PLAYER_ZONES: usize = 8;
const ZONES: usize = SHARED_ZONES + PLAYER_ZONES * MAX_PLAYERS;

impl Zone {
    fn index(self) -> usize {
        let of = |p: Player, i: usize| SHARED_ZONES + PLAYER_ZONES * p.0 as usize + i;
        match self {
            Zone::Deck(age) => age as usize - 1,
            Zone::Available => MAX_AGE as usize,
            Zone::Junk => MAX_AGE as usize + 1,
            Zone::Hand(p) => of(p, 0),
            Zone::Score(p) => of(p, 1),
            Zone::Achievements(p) => of(p, 2),
            Zone::Pile(p, color) => of(p, 3 + color as usize),
        }
    }

    fn from_index(i: usize) -> Zone {
        if i < MAX_AGE as usize {
            return Zone::Deck(i as u8 + 1);
        }
        if i == MAX_AGE as usize {
            return Zone::Available;
        }
        if i == MAX_AGE as usize + 1 {
            return Zone::Junk;
        }
        let p = Player(((i - SHARED_ZONES) / PLAYER_ZONES) as u8);
        match (i - SHARED_ZONES) % PLAYER_ZONES {
            0 => Zone::Hand(p),
            1 => Zone::Score(p),
            2 => Zone::Achievements(p),
            c => Zone::Pile(p, Color::ALL[c - 3]),
        }
    }

    pub fn owner(self) -> Option<Player> {
        match self {
            Zone::Hand(p) | Zone::Score(p) | Zone::Achievements(p) | Zone::Pile(p, _) => Some(p),
            Zone::Deck(_) | Zone::Available | Zone::Junk => None,
        }
    }

    /// The player who may look at the fronts of these face-down cards.
    fn looker(self) -> Option<Player> {
        match self {
            Zone::Hand(p) | Zone::Score(p) => Some(p),
            _ => None,
        }
    }

    fn is_face_up(self) -> bool {
        matches!(self, Zone::Pile(..))
    }
}

/// Which end of a zone a card is put at. For a pile, `Front` is the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Front,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Splay {
    Left,
    Right,
    Up,
    Aslant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Special {
    Monument,
    Empire,
    World,
    Wonder,
    Universe,
}

impl Special {
    pub const ALL: [Special; 5] = [
        Special::Monument,
        Special::Empire,
        Special::World,
        Special::Wonder,
        Special::Universe,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Special::Monument => "Monument",
            Special::Empire => "Empire",
            Special::World => "World",
            Special::Wonder => "Wonder",
            Special::Universe => "Universe",
        }
    }

    pub fn from_name(name: &str) -> Option<Special> {
        Special::ALL.into_iter().find(|s| s.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialPlace {
    Available,
    Claimed(Player),
    Junked,
}

/// A set of observers: one bit per player, and one for the public.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Seen(u8);

impl Seen {
    pub const NOBODY: Seen = Seen(0);
    pub const EVERYONE: Seen = Seen(0xff);

    pub(crate) fn player(p: Player) -> Seen {
        Seen(1 << p.0)
    }

    fn with(self, other: Seen) -> Seen {
        Seen(self.0 | other.0)
    }

    pub fn by(self, viewer: Viewer) -> bool {
        match viewer {
            Viewer::Full => self.0 != 0,
            Viewer::Seat(p) => self.0 & (1 << p.0) != 0,
            Viewer::Public => self.0 & 0x80 != 0,
        }
    }
}

/// Whose knowledge a log or a view is limited to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viewer {
    /// Everything that any player has seen.
    Full,
    Seat(Player),
    /// Only what everybody at the table has seen.
    Public,
}

const NONE: u8 = 0xff;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Zones {
    // Each zone is a doubly linked list threaded through these arrays.
    zone: [u8; COUNT],
    next: [u8; COUNT],
    prev: [u8; COUNT],
    first: [u8; ZONES],
    last: [u8; ZONES],
    len: [u8; ZONES],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct State {
    zones: Zones,
    /// The front of each card, if it is known at all.
    identity: [u8; COUNT],
    /// Who knows the front of each card.
    seen: [Seen; COUNT],
    splay: [[Option<Splay>; 5]; MAX_PLAYERS],
    special: [SpecialPlace; 5],
    players: u8,
    lost: [bool; MAX_PLAYERS],
    pub(crate) round: u32,
    /// Who took the first turn. A new round starts with them.
    pub(crate) first: Player,
    pub(crate) turn: Player,
    pub(crate) actions_left: u8,
}

impl State {
    /// All cards in their decks, in no meaningful order and unidentified.
    pub(crate) fn new(players: u8) -> State {
        assert!((2..=MAX_PLAYERS as u8).contains(&players));
        let mut state = State {
            zones: Zones {
                zone: [NONE; COUNT],
                next: [NONE; COUNT],
                prev: [NONE; COUNT],
                first: [NONE; ZONES],
                last: [NONE; ZONES],
                len: [0; ZONES],
            },
            identity: [NONE; COUNT],
            seen: [Seen::NOBODY; COUNT],
            splay: [[None; 5]; MAX_PLAYERS],
            special: [SpecialPlace::Available; 5],
            players,
            lost: [false; MAX_PLAYERS],
            round: 1,
            first: Player(0),
            turn: Player(0),
            actions_left: 2,
        };
        for card in (0..COUNT as u8).map(Card) {
            state.link(card, Zone::Deck(card.age()), End::Back);
        }
        state
    }

    /// Shuffled decks, with every card identified.
    pub(crate) fn shuffled(players: u8, rng: &mut Rng) -> State {
        let mut state = State::new(players);
        for age in 1..=MAX_AGE {
            let cards: Vec<Card> = state.cards(Zone::Deck(age)).collect();
            let mut fronts: Vec<u8> = cards.iter().map(|c| c.0).collect();
            rng.shuffle(&mut fronts);
            for (card, front) in cards.into_iter().zip(fronts) {
                state.set_identity(card, Some(CardId(front)));
            }
        }
        state
    }

    // ---- Players ----

    /// Everyone still in the game, in seat order.
    pub fn players(&self) -> impl Iterator<Item = Player> + use<> {
        let (n, lost) = (self.players, self.lost);
        (0..n).filter(move |&i| !lost[i as usize]).map(Player)
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    /// Whose turn it is.
    pub fn turn(&self) -> Player {
        self.turn
    }

    pub fn actions_left(&self) -> u8 {
        self.actions_left
    }

    pub fn player_count(&self) -> u8 {
        self.players
    }

    pub fn has_lost(&self, player: Player) -> bool {
        self.lost[player.0 as usize]
    }

    /// Everyone else still in the game, clockwise from this player's left.
    pub fn others(&self, player: Player) -> impl Iterator<Item = Player> + use<> {
        let (n, lost) = (self.players, self.lost);
        (1..n)
            .map(move |i| Player((player.0 + i) % n))
            .filter(move |p| !lost[p.0 as usize])
    }

    /// Junks everything the player has and takes them out of the game.
    pub(crate) fn eliminate(&mut self, player: Player) {
        let mut zones = vec![player.hand(), player.score(), Zone::Achievements(player)];
        zones.extend(Color::ALL.map(|c| Zone::Pile(player, c)));
        for zone in zones {
            while let Some(card) = self.first(zone) {
                self.move_card(card, Zone::Junk, End::Back);
            }
        }
        for place in &mut self.special {
            if *place == SpecialPlace::Claimed(player) {
                *place = SpecialPlace::Junked;
            }
        }
        self.lost[player.0 as usize] = true;
    }

    // ---- Cards ----

    pub fn cards(&self, zone: Zone) -> Cards<'_> {
        Cards {
            zones: &self.zones,
            next: self.zones.first[zone.index()],
        }
    }

    pub fn first(&self, zone: Zone) -> Option<Card> {
        self.cards(zone).next()
    }

    pub fn len(&self, zone: Zone) -> usize {
        self.zones.len[zone.index()] as usize
    }

    pub fn zone_of(&self, card: Card) -> Zone {
        Zone::from_index(self.zones.zone[card.0 as usize] as usize)
    }

    pub fn identity(&self, card: Card) -> Option<CardId> {
        let id = self.identity[card.0 as usize];
        (id != NONE).then_some(CardId(id))
    }

    pub fn find(&self, id: CardId) -> Option<Card> {
        let at = self.identity.iter().position(|&i| i == id.0);
        at.map(|i| Card(i as u8))
    }

    pub fn seen(&self, card: Card) -> Seen {
        self.seen[card.0 as usize]
    }

    /// The card's front, if the viewer knows it.
    pub fn identity_seen_by(&self, card: Card, viewer: Viewer) -> Option<CardId> {
        self.identity(card).filter(|_| self.seen(card).by(viewer))
    }

    pub(crate) fn set_identity(&mut self, card: Card, id: Option<CardId>) {
        debug_assert!(id.is_none_or(|id| id.def().age == card.age()));
        self.identity[card.0 as usize] = id.map_or(NONE, |id| id.0);
    }

    pub(crate) fn show(&mut self, card: Card, to: Seen) {
        let seen = &mut self.seen[card.0 as usize];
        *seen = seen.with(to);
    }

    /// Other face-down cards that look the same as this one from the outside.
    pub(crate) fn lookalikes(&self, card: Card) -> Vec<Card> {
        let zone = self.zone_of(card);
        if zone.looker().is_none() {
            return Vec::new();
        }
        self.cards(zone)
            .filter(|&c| c != card && c.age() == card.age())
            .collect()
    }

    /// Moves a card, keeping track of who knows what.
    pub(crate) fn move_card(&mut self, card: Card, to: Zone, end: End) {
        let from = self.zone_of(card);
        let mut sees = Seen::NOBODY;
        if from.is_face_up() || to.is_face_up() {
            sees = Seen::EVERYONE;
        }
        for p in [from.looker(), to.looker()].into_iter().flatten() {
            sees = sees.with(Seen::player(p));
        }
        // Someone who can't see which of several lookalikes was moved no
        // longer knows which is which.
        let mut group = self.lookalikes(card);
        if !group.is_empty() {
            group.push(card);
            for c in group {
                self.seen[c.0 as usize].0 &= sees.0;
            }
        }
        self.unlink(card);
        self.link(card, to, end);
        self.show(card, sees);
        // A pile of zero or one cards forgets its splay.
        for zone in [from, to] {
            if let Zone::Pile(p, color) = zone
                && self.len(zone) < 2
            {
                self.splay[p.0 as usize][color as usize] = None;
            }
        }
    }

    fn link(&mut self, card: Card, zone: Zone, end: End) {
        let (c, i, z) = (card.0 as usize, zone.index(), &mut self.zones);
        z.zone[c] = i as u8;
        z.len[i] += 1;
        let neighbour = match end {
            End::Front => std::mem::replace(&mut z.first[i], card.0),
            End::Back => std::mem::replace(&mut z.last[i], card.0),
        };
        (z.prev[c], z.next[c]) = match end {
            End::Front => (NONE, neighbour),
            End::Back => (neighbour, NONE),
        };
        match (neighbour, end) {
            (NONE, End::Front) => z.last[i] = card.0,
            (NONE, End::Back) => z.first[i] = card.0,
            (n, End::Front) => z.prev[n as usize] = card.0,
            (n, End::Back) => z.next[n as usize] = card.0,
        }
    }

    fn unlink(&mut self, card: Card) {
        let z = &mut self.zones;
        let c = card.0 as usize;
        let (i, prev, next) = (z.zone[c] as usize, z.prev[c], z.next[c]);
        match prev {
            NONE => z.first[i] = next,
            p => z.next[p as usize] = next,
        }
        match next {
            NONE => z.last[i] = prev,
            n => z.prev[n as usize] = prev,
        }
        z.len[i] -= 1;
    }

    // ---- Boards ----

    /// The colors the player has, in board order.
    pub fn colors(&self, player: Player) -> Vec<Color> {
        let has = |c: &Color| self.len(Zone::Pile(player, *c)) > 0;
        Color::ALL.into_iter().filter(has).collect()
    }

    pub fn top(&self, player: Player, color: Color) -> Option<Card> {
        self.first(Zone::Pile(player, color))
    }

    pub fn tops(&self, player: Player) -> impl Iterator<Item = Card> {
        Color::ALL
            .into_iter()
            .filter_map(move |c| self.top(player, c))
    }

    /// The value of the player's highest top card, or 0 without any.
    pub fn highest_top(&self, player: Player) -> u8 {
        self.tops(player).map(Card::age).max().unwrap_or(0)
    }

    pub fn splay(&self, player: Player, color: Color) -> Option<Splay> {
        self.splay[player.0 as usize][color as usize]
    }

    /// Whether splaying would change anything (rulebook p 14).
    pub fn can_splay(&self, player: Player, color: Color, splay: Splay) -> bool {
        self.len(Zone::Pile(player, color)) > 1 && self.splay(player, color) != Some(splay)
    }

    pub(crate) fn set_splay(&mut self, player: Player, color: Color, splay: Option<Splay>) {
        self.splay[player.0 as usize][color as usize] = splay;
    }

    /// How many of an icon are visible on the player's board.
    pub fn icons(&self, player: Player, icon: Icon) -> usize {
        let mut total = 0;
        for color in Color::ALL {
            // Slots are top left, then bottom left, middle and right.
            let revealed: &[usize] = match self.splay(player, color) {
                None => &[],
                Some(Splay::Left) => &[3],
                Some(Splay::Right) => &[0, 1],
                Some(Splay::Up) => &[1, 2, 3],
                Some(Splay::Aslant) => &[0, 1, 2, 3],
            };
            for (depth, card) in self.cards(Zone::Pile(player, color)).enumerate() {
                let slots = if depth == 0 { &[0, 1, 2, 3] } else { revealed };
                if slots.is_empty() {
                    break;
                }
                let icons = &self
                    .identity(card)
                    .expect("board cards are known")
                    .def()
                    .icons;
                total += slots.iter().filter(|&&s| icons[s] == Some(icon)).count();
            }
        }
        total
    }

    // ---- Score and achievements ----

    pub fn score(&self, player: Player) -> u32 {
        self.cards(player.score()).map(|c| c.age() as u32).sum()
    }

    pub fn special(&self, special: Special) -> SpecialPlace {
        self.special[special as usize]
    }

    pub(crate) fn set_special(&mut self, special: Special, place: SpecialPlace) {
        self.special[special as usize] = place;
    }

    pub fn achievements(&self, player: Player) -> usize {
        let claimed = |s: &&SpecialPlace| **s == SpecialPlace::Claimed(player);
        self.len(Zone::Achievements(player)) + self.special.iter().filter(claimed).count()
    }
}

/// The cards in a zone, from the front.
pub struct Cards<'a> {
    zones: &'a Zones,
    next: u8,
}

impl Iterator for Cards<'_> {
    type Item = Card;

    fn next(&mut self) -> Option<Card> {
        if self.next == NONE {
            return None;
        }
        let card = Card(self.next);
        self.next = self.zones.next[self.next as usize];
        Some(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P1: Player = Player(0);
    const P2: Player = Player(1);

    fn known() -> State {
        let mut s = State::new(2);
        for i in 0..COUNT as u8 {
            s.set_identity(Card(i), Some(CardId(i)));
        }
        s
    }

    #[test]
    fn zones_keep_order_and_round_trip() {
        for i in 0..ZONES {
            assert_eq!(Zone::from_index(i).index(), i);
        }
        let mut s = known();
        s.move_card(Card(3), P1.hand(), End::Back);
        s.move_card(Card(4), P1.hand(), End::Back);
        s.move_card(Card(5), P1.hand(), End::Front);
        s.move_card(Card(3), P2.hand(), End::Back);
        assert_eq!(s.cards(P1.hand()).collect::<Vec<_>>(), [Card(5), Card(4)]);
        assert_eq!(
            (s.len(P1.hand()), s.len(P2.hand()), s.len(Zone::Deck(1))),
            (2, 1, 12)
        );
    }

    #[test]
    fn splays_reveal_the_printed_slots() {
        // Writing on top of Tools.
        let mut s = known();
        let find = |n: u16| Card(CardId::from_number(n).unwrap().0);
        let (writing, tools) = (find(12), find(11));
        assert_eq!(
            CardId::from_number(11).unwrap().def().icons,
            [
                None,
                Some(Icon::Concept),
                Some(Icon::Concept),
                Some(Icon::Authority)
            ]
        );
        let pile = Zone::Pile(P1, Color::Blue);
        s.move_card(tools, pile, End::Front);
        s.move_card(writing, pile, End::Front);
        let count = |s: &State| (s.icons(P1, Icon::Concept), s.icons(P1, Icon::Authority));
        // Writing has two concept and no authority.
        assert_eq!(count(&s), (2, 0));
        for (splay, icons) in [
            (Splay::Left, (2, 1)),
            (Splay::Right, (3, 0)),
            (Splay::Up, (4, 1)),
            (Splay::Aslant, (4, 1)),
        ] {
            assert!(s.can_splay(P1, Color::Blue, splay));
            s.set_splay(P1, Color::Blue, Some(splay));
            assert!(!s.can_splay(P1, Color::Blue, splay));
            assert_eq!(count(&s), icons, "{splay:?}");
        }
        s.move_card(writing, P1.hand(), End::Back);
        assert_eq!(s.splay(P1, Color::Blue), None);
    }

    #[test]
    fn knowledge_follows_what_players_can_see() {
        let mut s = known();
        let knows = |s: &State, c: Card, p| s.identity_seen_by(c, Viewer::Seat(p)).is_some();
        let (a, b) = (Card(0), Card(1));
        s.move_card(a, P1.hand(), End::Back);
        assert!(knows(&s, a, P1) && !knows(&s, a, P2));
        // p2 takes it: p1 remembers what it was.
        s.move_card(a, P2.hand(), End::Back);
        assert!(knows(&s, a, P1) && knows(&s, a, P2));
        // p2 draws another 1 and returns one of the two unseen.
        s.move_card(b, P2.hand(), End::Back);
        s.move_card(b, Zone::Deck(1), End::Back);
        assert!(!knows(&s, a, P1) && !knows(&s, b, P1));
        assert!(knows(&s, a, P2) && knows(&s, b, P2));
        // Melding shows it to everyone, including onlookers.
        s.move_card(a, Zone::Pile(P2, Color::Red), End::Front);
        assert!(s.identity_seen_by(a, Viewer::Public).is_some());
    }
}
