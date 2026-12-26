//! Players that aren't people.

use crate::game::Game;
use crate::rng::Rng;
use crate::state::Viewer;
use crate::view::View;

pub trait Bot {
    /// Picks one of `view.decision`'s options, by index.
    fn choose(&mut self, view: &View) -> usize;
}

/// Picks any option. Useless as an opponent, good at finding bugs.
pub struct RandomBot(Rng);

impl RandomBot {
    pub fn new(seed: u64) -> RandomBot {
        RandomBot(Rng::new(seed))
    }
}

impl Bot for RandomBot {
    fn choose(&mut self, view: &View) -> usize {
        let decision = view.decision.as_ref().expect("asked to choose");
        self.0.below(decision.options.len())
    }
}

/// Plays a game to its end. The first bot is p1.
pub fn play_out(mut game: Game, bots: &mut [Box<dyn Bot>]) -> Game {
    while let Some(decision) = game.decision() {
        let player = decision.player;
        let view = game.view(Viewer::Seat(player));
        let index = bots[player.seat() as usize - 1].choose(&view);
        game = game
            .play_option(index)
            .expect("bots choose a listed option");
    }
    game
}

/// Plays a game between random bots.
pub fn random_game(players: u8, seed: u64) -> Game {
    let bot = |i| Box::new(RandomBot::new(seed ^ (i + 1) << 32)) as Box<dyn Bot>;
    let mut bots: Vec<_> = (0..players as u64).map(bot).collect();
    play_out(Game::new(players, seed), &mut bots)
}
