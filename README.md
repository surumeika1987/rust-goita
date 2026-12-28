# goita

`goita` is a Rust crate that provides the core piece and board logic, game flow, and public API for the Japanese game Goita.

See the [API documentation on docs.rs](https://docs.rs/goita) for details.

[日本語版 README](./README_ja.md)

## Features

- `Board`: board state
- `Piece`: Goita pieces
- `PlayerAction`: player actions
- `GoitaGame`: management of the full game, including scores and rounds
- `GoitaRound`: round state and turn management
- `GoitaRule`: game rule settings
- `ApplyResult`, `DealEvent`, `RoundResult`, and `GameResult`: action, deal, and result types

## Quick start

```rust
use goita::{BoardDirection, GoitaGame, GoitaRule};

let mut game = GoitaGame::new_with_seed(GoitaRule::default(), BoardDirection::North, 42);
let _deal_event = game.start_new_round()?;

assert!(game.check_game_over().is_none());
# Ok::<(), goita::Error>(())
```

## License

This project is licensed under the [MIT License](./LICENSE-MIT).
