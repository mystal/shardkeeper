//! Shardkeeper plugins
//!
//! Plugin structure:
//! - ShardkeeperPlugin (orchestrator)
//!   ├── UiPlugin - Ratatui rendering
//!   ├── InputPlugin - Input handling
//!   ├── ViewportPlugin - 1-bit map rendering
//!   ├── MapPlugin - bevy_map_editor integration
//!   ├── PlayerPlugin - Player entity
//!   ├── OverlayPlugin - Overlay management
//!   └── CombatPlugin - Turn-based combat

mod input;
mod ui;

pub use input::InputPlugin;
pub use ui::UiPlugin;

use bevy::prelude::*;
use bevy_ratatui_camera::{RatatuiCamera, RatatuiCameraStrategy};

/// Marker component for the player-controlled sprite
#[derive(Component)]
struct PlayerSprite;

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
            .insert_resource(ClearColor(Color::BLACK))
            // Plugins
            .add_plugins((
                UiPlugin,
                InputPlugin,
            ))
            // Startup
            .add_systems(Startup, (setup, setup_camera))
            // Update
            .add_systems(Update, sync_sprite_to_player);
    }
}

fn setup(mut game_state: ResMut<GameState>) {
    game_state.add_system_message("Welcome to Shardkeeper.");
    game_state.add_system_message("You stand in the Nexus Hub, a crossroads of the digital frontier.");
}

/// Setup the Ratatui camera for sprite rendering to terminal
fn setup_camera(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Camera at origin - use default projection (RatatuiCamera handles sizing)
    commands.spawn((
        RatatuiCamera::default(),
        RatatuiCameraStrategy::halfblocks(),
        Camera2d,
    ));

    // Player sprite (will move with player position)
    commands.spawn((
        Sprite::from_image(asset_server.load("sprites/bevy_pixel_dark.png")),
        Transform::from_xyz(0.0, 0.0, 0.0),
        PlayerSprite,
    ));
}

/// Sync sprite position to follow the player (camera stays at origin)
fn sync_sprite_to_player(
    game_state: Res<GameState>,
    mut sprite_query: Query<&mut Transform, With<PlayerSprite>>,
) {
    let Ok(mut transform) = sprite_query.single_mut() else { return };

    let scale = 16.0; // pixels per grid tile
    transform.translation.x = game_state.player_position.x as f32 * scale;
    transform.translation.y = -game_state.player_position.y as f32 * scale; // Y inverted for screen coords
}
