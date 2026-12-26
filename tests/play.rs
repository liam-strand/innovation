//! Plays random games and checks that what is written down replays the same.

use innovation::bot::random_game;
use innovation::cards::CardId;
use innovation::replay::replay;
use innovation::state::Zone;
use innovation::{Color, Game, Player, Viewer};
use std::collections::HashSet;
use std::ops::Range;

/// Which games to play. For a longer test, set `SEEDS`, for example to
/// `1000..2000`.
fn seeds() -> Range<u64> {
    let Ok(text) = std::env::var("SEEDS") else {
        return 0..150;
    };
    let (first, end) = text.split_once("..").expect("SEEDS is like 0..150");
    first.parse().unwrap()..end.parse().unwrap()
}

fn viewers(players: u8) -> Vec<Viewer> {
    let seats = (1..=players).map(|s| Viewer::Seat(Player::from_seat(s).unwrap()));
    seats.chain([Viewer::Full, Viewer::Public]).collect()
}

/// Every card is in exactly one place.
fn check_cards(game: &Game) {
    let state = game.state();
    let mut zones: Vec<Zone> = (1..=11).map(Zone::Deck).collect();
    zones.extend([Zone::Available, Zone::Junk]);
    for i in 1..=state.player_count() {
        let p = Player::from_seat(i).unwrap();
        zones.extend([Zone::Hand(p), Zone::Score(p), Zone::Achievements(p)]);
        zones.extend(Color::ALL.map(|c| Zone::Pile(p, c)));
    }
    let cards = zones.iter().flat_map(|&z| state.cards(z));
    let fronts: HashSet<CardId> = cards.map(|c| state.identity(c).unwrap()).collect();
    assert_eq!(fronts.len(), 115);
    assert_eq!(zones.iter().map(|&z| state.len(z)).sum::<usize>(), 115);
}

fn check_game(players: u8, seed: u64) {
    let game = random_game(players, seed);
    check_cards(&game);
    assert!(game.result().is_some());
    for viewer in viewers(players) {
        let text = game.record(viewer).to_string();
        let replayed = replay(&text).unwrap_or_else(|e| {
            let line = text.lines().nth(e.line - 1).unwrap_or_default();
            panic!("{players} players, seed {seed}, {viewer:?}: {e}\n{line}")
        });
        assert_eq!(replayed.game.result(), game.result());
        // Someone replaying their own log ends up knowing just as much.
        assert_eq!(
            replayed.game.view(viewer),
            game.view(viewer),
            "{players} players, seed {seed}, {viewer:?}"
        );
        assert_eq!(replayed.game.record(viewer).to_string(), text);
        if viewer == Viewer::Full {
            assert_eq!(replayed.unverified, []);
            // A full log can be reduced to anyone's.
            for other in viewers(players) {
                assert_eq!(replayed.game.record(other), game.record(other));
            }
        }
    }
}

#[test]
fn two_player_games_replay_from_every_side() {
    seeds().for_each(|seed| check_game(2, seed));
}

#[test]
fn three_player_games_replay_from_every_side() {
    seeds().for_each(|seed| check_game(3, seed));
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let text = |seed| random_game(3, seed).record(Viewer::Full).to_string();
    assert_eq!(text(5), text(5));
    assert_ne!(text(5), text(6));
}
