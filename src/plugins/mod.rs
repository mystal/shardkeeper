//! Shardkeeper plugins
//!
//! Plugin structure:
//! - ShardkeeperPlugin (orchestrator)
//!   - ViewportPlugin - Native Bevy 2D camera and sprites
//!   - TilemapPlugin - Tile sprite spawning
//!   - TuiPanelsPlugin - bevy_tui_texture panel rendering
//!   - InputPlugin - Native Bevy input handling

mod input;
mod tilemap;
mod tui_panels;
pub mod viewport;

pub use input::InputPlugin;
pub use tilemap::TilemapPlugin;
pub use tui_panels::TuiPanelsPlugin;
pub use viewport::ViewportPlugin;

use bevy::prelude::*;

use crate::entities::WorldEntities;
use crate::map::TileMap;
use crate::state::{AppState, GameState};

/// Main orchestrator plugin
pub struct ShardkeeperPlugin;

impl Plugin for ShardkeeperPlugin {
    fn build(&self, app: &mut App) {
        app
            // States
            .init_state::<AppState>()
            // Resources
            .init_resource::<GameState>()
            .init_resource::<TileMap>()
            .insert_resource(WorldEntities::demo())
            // Plugins
            .add_plugins((
                ViewportPlugin,
                TilemapPlugin,
                TuiPanelsPlugin,
                InputPlugin,
            ))
            // Startup
            .add_systems(Startup, setup);
    }
}

/// Initial setup system
pub fn setup(mut game_state: ResMut<GameState>) {
    game_state.add_system_message("Welcome to Shardkeeper.");
    game_state
        .add_system_message("You stand in the Nexus Hub, a crossroads of the digital frontier.");
}
