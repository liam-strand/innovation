//! The command line tool.

use clap::{Parser, Subcommand};
use innovation::game::Game;
use innovation::replay::{Replay, replay};
use innovation::state::{Player, Viewer};
use innovation::{bot, notation};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Tools for games of Innovation Ultimate. A FILE of "-" is standard input.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that a file is written correctly, without replaying it
    Parse { file: PathBuf },
    /// Replay a game, checking it against the rules, and print a position
    Replay {
        file: PathBuf,
        /// Show the position at this point instead of at the end, such as 3.p2
        /// (before their turn) or 3.p2/1 (when they have one action left)
        #[arg(long)]
        at: Option<String>,
        /// Whose knowledge to show: full, public, p1, ...
        #[arg(long = "as", value_parser = viewer, default_value = "full")]
        viewer: Viewer,
    },
    /// Rewrite a game as somebody else would have written it down
    Redact {
        file: PathBuf,
        /// Whose knowledge to keep: full, public, p1, ...
        #[arg(long = "as", value_parser = viewer)]
        viewer: Viewer,
    },
    /// Play a game between random bots and print it
    Random {
        #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(2..=3))]
        players: u8,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Whose knowledge to write down: full, public, p1, ...
        #[arg(long = "as", value_parser = viewer, default_value = "full")]
        viewer: Viewer,
    },
}

fn viewer(name: &str) -> Result<Viewer, String> {
    match name {
        "full" => return Ok(Viewer::Full),
        "public" => return Ok(Viewer::Public),
        _ => {}
    }
    let seat = name.strip_prefix('p').and_then(|n| n.parse().ok());
    let player = seat.and_then(Player::from_seat);
    player
        .map(Viewer::Seat)
        .ok_or("expected full, public or a player such as p1".into())
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<String, String> {
    match command {
        Command::Parse { file } => {
            let parsed = notation::parse(&read(&file)?);
            parsed.map_err(|e| format!("{}:{e}", file.display()))?;
            Ok("ok\n".into())
        }
        Command::Replay { file, at, viewer } => {
            let replayed = load(&file)?;
            for note in &replayed.unverified {
                eprintln!("{}:{note} (unverified)", file.display());
            }
            let game = match at {
                Some(at) => find(&replayed, &at)?,
                None => &replayed.game,
            };
            check_seat(game, viewer)?;
            let mut output = format!("{}\n", game.position(viewer));
            if let Some(result) = game.record(viewer).result {
                output += &format!("{result}\n");
            }
            Ok(output)
        }
        Command::Redact { file, viewer } => {
            let replayed = load(&file)?;
            check_seat(&replayed.game, viewer)?;
            if replayed.viewer != Viewer::Full && replayed.viewer != viewer {
                let warning = "warning: this isn't a full log, so the result may lack cards";
                eprintln!("{warning} that viewer saw");
            }
            Ok(replayed.game.record(viewer).to_string())
        }
        Command::Random {
            players,
            seed,
            viewer,
        } => {
            let game = bot::random_game(players, seed);
            check_seat(&game, viewer)?;
            Ok(game.record(viewer).to_string())
        }
    }
}

fn read(file: &Path) -> Result<String, String> {
    let mut text = String::new();
    let result = match file.to_str() {
        Some("-") => std::io::stdin().read_to_string(&mut text),
        _ => std::fs::File::open(file).and_then(|mut f| f.read_to_string(&mut text)),
    };
    match result {
        Ok(_) => Ok(text),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

fn load(file: &Path) -> Result<Replay, String> {
    replay(&read(file)?).map_err(|e| format!("{}:{e}", file.display()))
}

fn check_seat(game: &Game, viewer: Viewer) -> Result<(), String> {
    match viewer {
        Viewer::Seat(p) if p.seat() > game.state().player_count() => {
            Err(format!("{p} isn't in this game"))
        }
        _ => Ok(()),
    }
}

/// The game when it was this player's turn: "3.p2" or "3.p2/1".
fn find<'a>(replayed: &'a Replay, at: &str) -> Result<&'a Game, String> {
    let (turn, left) = match at.split_once('/') {
        Some((turn, left)) => (turn, Some(left)),
        None => (at, None),
    };
    let is_it = |game: &&Game| {
        let state = game.state();
        format!("{}.{}", state.round(), state.turn()) == turn
            && left.is_none_or(|l| l == state.actions_left().to_string())
    };
    let mut games = replayed.before.iter().chain([&replayed.game]);
    games.find(is_it).ok_or(format!("the game has no {at}"))
}
