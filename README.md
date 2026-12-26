# Innovation

A rules engine for the card game Innovation Ultimate, with a compact notation
for writing games down.

So far it knows the four actions, sharing, demands, achievements and hidden
information for 2 or 3 players with the base set. All 115 cards can be drawn,
melded, scored and so on. The effects of those above age 1 are still being
added, so not all of them can be used for a Dogma action yet.

## Trying it

```sh
cargo run -- random --seed 3 > game.txt       # a game between random bots
cargo run -- replay game.txt                  # check it and show the end
cargo run -- replay game.txt --at 6.p1 --as p2   # what p2 knew at that point
cargo run -- redact game.txt --as p1          # the log p1 could have written
cargo test
SEEDS=1000..2000 cargo test --test play       # more random games than usual
```

The notation is defined in [`innovation-notation.ebnf`](innovation-notation.ebnf),
which ends with an example.

## How it fits together

| File | What it does |
|---|---|
| `src/notation/` | Reads and writes the notation, expansions included |
| `src/cards/` | What each card says: data and effects in one place, by age |
| `src/fx/` | The toolkit effects are written in |
| `src/rules.rs` | Setup, turns, dogma order, sharing, winning |
| `src/state.rs` | Where every card is and who knows what it is |
| `src/decision.rs` | The choices players make |
| `src/event.rs` | What happened, step by step |
| `src/game.rs` | Plays a game one decision at a time |
| `src/view.rs` | What one player can see; all that a bot gets |
| `src/record.rs`, `src/position.rs` | Write games and positions down |
| `src/replay/` | Checks a written game against the rules |

Playing looks like this. A game never changes; playing gives a new one, so you
can branch off at any point, even halfway through a card.

```rust
let game = Game::new(2, seed);
let decision = game.decision();          // who chooses, and from what
let after = game.play_option(0)?;        // `game` is still where it was
let seen = after.view(Viewer::Seat(p));  // only what that player knows
```

To do so, the engine runs the current action again from its start with one more
answer. Card effects are plain functions that don't need to know about this:

```rust
Normal(|fx| {
    if let Some(card) = fx.may(Return, fx.hand())? {
        fx.draw_and(Score, card.age() + 1)?;
    }
    Ok(())
})
```

### Adding a card

Replace its `Todo` or `TodoDemand` in `src/cards/age??.rs`, then add a test to
`tests/cards/age??.rs`, worked out from the printed card rather than from what the
engine does.

`download_cards.py` and `download_metadata.py` fetch card images and texts from
the publisher's site for reference. They aren't part of this repository.
