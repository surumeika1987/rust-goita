//! Core game logic and public API for Goita.
//!
//! The core logic is implemented in `src/lib.rs`, with `GoitaGame` and
//! `GoitaRound` as the main entry points, plus game rules, action results, and
//! related domain types.
//!
//! # Example
//! ```rust
//! use goita::{BoardDirection, GoitaGame, GoitaRule};
//!
//! let mut game = GoitaGame::new_with_seed(GoitaRule::default(), BoardDirection::North, 42);
//! let _deal_event = game.start_new_round()?;
//!
//! assert!(game.check_game_over().is_none());
//! # Ok::<(), goita::Error>(())
//! ```

mod board;
mod game;
mod hand;
mod piece;
mod round;
mod types;

pub use board::{Board, BoardDirection, PieceWithFacing, PlayerAction, Team};
pub use game::GoitaGame;
pub use hand::Hand;
pub use piece::{DEFAULT_PIECES, Piece};
pub use round::GoitaRound;
pub use types::{
    ApplyResult, DealEvent, Error, GameResult, GoitaRule, HandRank, InvalidPlaceError, RoundResult,
};
