//! War Automata: a grid-based battle simulation where units follow
//! simple local rules.
//!
//! Use [`Setup`] to place units for each team, then turn the board into a
//! [`Battle`] and call [`Battle::round`] until [`Battle::outcome`] is no
//! longer [`Outcome::Ongoing`]. The binary (`src/main.rs`) draws this with
//! Macroquad.

mod battle;
mod board;
mod rules;
mod setup;
mod unit;

pub use battle::{Battle, Outcome, ROUND_LIMIT};
pub use board::Board;
pub use rules::{Effect, EffectKind, is_boosted};
pub use setup::{PlaceError, Setup};
pub use unit::{Stats, Team, Unit, UnitKind};
