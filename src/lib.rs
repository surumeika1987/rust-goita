//! Core game logic and public API for Goita.
//!
//! This crate provides the `GoitaGame` and `GoitaRound` types, game rules,
//! action results, and related domain types for building Goita applications.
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
