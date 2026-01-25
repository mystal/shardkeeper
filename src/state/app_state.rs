//! Top-level application states

use bevy::prelude::*;

/// Top-level application states
#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
pub enum AppState {
    /// Loading maps and assets
    #[default]
    Loading,
    /// Title screen
    MainMenu,
    /// Main gameplay
    InGame,
}
