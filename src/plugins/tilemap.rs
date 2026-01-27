//! Tilemap Plugin - Native Bevy 2D tilemap rendering
//!
//! Spawns tile sprites for the game map using native Bevy Sprite components.

use bevy::prelude::*;

use crate::map::TileMap;
use crate::plugins::viewport::{TilesetAtlas, TileSprite, TILE_SIZE};

/// Plugin for tilemap rendering
pub struct TilemapPlugin;

impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_tilemap.after(super::viewport::setup_viewport));
    }
}

/// Spawn all tile sprites for the map
fn spawn_tilemap(
    mut commands: Commands,
    tile_map: Res<TileMap>,
    tileset: Option<Res<TilesetAtlas>>,
) {
    let Some(tileset) = tileset else {
        warn!("TilesetAtlas not available when spawning tilemap");
        return;
    };

    info!("Spawning tilemap: {}x{} tiles", tile_map.width, tile_map.height);

    for y in 0..tile_map.height as i32 {
        for x in 0..tile_map.width as i32 {
            let tile = tile_map.get(x, y);
            let sprite_index = tile.sprite_index() as usize;

            // Get tint color based on tile type
            let color = match tile {
                crate::map::Tile::Floor => Color::srgb(0.24, 0.24, 0.27),  // Dark gray
                crate::map::Tile::Wall => Color::srgb(0.55, 0.55, 0.59),   // Light gray
                crate::map::Tile::Door => Color::srgb(0.71, 0.55, 0.31),   // Brown/gold
                crate::map::Tile::Terminal => Color::srgb(0.0, 1.0, 0.78), // Cyan
                crate::map::Tile::Void => Color::srgb(0.08, 0.08, 0.10),   // Very dark
            };

            commands.spawn((
                Sprite {
                    image: tileset.texture.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: tileset.layout.clone(),
                        index: sprite_index,
                    }),
                    color,
                    ..default()
                },
                Transform::from_xyz(
                    x as f32 * TILE_SIZE,
                    -(y as f32 * TILE_SIZE),
                    0.0,  // Base layer
                ),
                TileSprite,
            ));
        }
    }

    info!("Tilemap spawned: {} sprites", tile_map.width * tile_map.height);
}
