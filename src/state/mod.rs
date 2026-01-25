//! Game state management
//!
//! This module contains the core state types for Shardkeeper:
//! - `AppState`: Top-level application states
//! - `InputMode`: How input is interpreted within the game
//! - `GameState`: The main game state resource

mod app_state;
mod game_state;
mod input_mode;

pub use app_state::AppState;
pub use game_state::*;
pub use input_mode::InputMode;
