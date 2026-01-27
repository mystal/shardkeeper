//! Viewport Plugin - Native Bevy 2D rendering
//!
//! Handles:
//! - Camera2D setup with viewport to exclude TUI panels
//! - Player sprite rendering
//! - Entity sprite rendering
//! - Camera follow player

use bevy::prelude::*;
use bevy::camera::Viewport;

use crate::entities::{EntityKind, WorldEntities};
use crate::state::GameState;
use crate::ui::layout_constants::*;
use crate::ui::UiColors;

/// Plugin for the game viewport with native Bevy 2D rendering
pub struct ViewportPlugin;

impl Plugin for ViewportPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_viewport.after(super::setup))
            .add_systems(Update, (
                sync_player_sprite,
                sync_camera_to_player,
                sync_entity_sprites,
            ));
    }
}

/// Resource holding the tileset texture atlas
#[derive(Resource)]
pub struct TilesetAtlas {
    pub texture: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

/// Marker component for the game camera
#[derive(Component)]
pub struct GameCamera;

/// Marker component for the player sprite
#[derive(Component)]
pub struct PlayerSprite;

/// Marker component for entity sprites, with their entity ID
#[derive(Component)]
pub struct EntitySprite {
    pub entity_id: u32,
}

/// Marker component for tile sprites
#[derive(Component)]
pub struct TileSprite;

/// Size of each tile in pixels
pub const TILE_SIZE: f32 = 16.0;

/// Setup the viewport camera and player sprite
pub fn setup_viewport(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    game_state: Res<GameState>,
    windows: Query<&Window>,
) {
    // Load tileset texture
    let texture: Handle<Image> = asset_server.load("sprites/monochrome_tilemap_transparent.png");

    // Create texture atlas layout (20x20 grid of 16x16 tiles with 1px spacing)
    let layout = TextureAtlasLayout::from_grid(
        UVec2::splat(16),  // tile size
        20, 20,            // columns, rows
        Some(UVec2::splat(1)),  // padding/spacing
        None,              // offset
    );
    let layout_handle = texture_atlas_layouts.add(layout);

    // Store atlas for later use
    commands.insert_resource(TilesetAtlas {
        texture: texture.clone(),
        layout: layout_handle.clone(),
    });

    // Get window dimensions for viewport calculation
    let window = windows.single().expect("No primary window found");
    let window_width = window.resolution.physical_width();
    let window_height = window.resolution.physical_height();

    // Calculate viewport area (excluding TUI panels)
    // Use shared constants for consistent layout with tui_panels.rs
    let viewport_x = 0;
    let viewport_y = STATUS_BAR_HEIGHT_PX;
    let viewport_width = window_width - INFO_PANEL_WIDTH_PX;
    let viewport_height = window_height - STATUS_BAR_HEIGHT_PX - HINTS_BAR_HEIGHT_PX;

    // Spawn Camera2D with viewport
    commands.spawn((
        Camera2d,
        Camera {
            viewport: Some(Viewport {
                physical_position: UVec2::new(viewport_x, viewport_y),
                physical_size: UVec2::new(viewport_width, viewport_height),
                ..default()
            }),
            ..default()
        },
        Transform::from_xyz(
            game_state.player_position.x as f32 * TILE_SIZE,
            -(game_state.player_position.y as f32 * TILE_SIZE),
            1000.0,
        ),
        GameCamera,
    ));

    // Spawn player sprite
    let player_color = bevy_color_from_ratatui(UiColors::PLAYER);
    commands.spawn((
        Sprite {
            image: texture.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: layout_handle.clone(),
                index: 240,  // Player sprite index (row 12, col 0)
            }),
            color: player_color,
            ..default()
        },
        Transform::from_xyz(
            game_state.player_position.x as f32 * TILE_SIZE,
            -(game_state.player_position.y as f32 * TILE_SIZE),
            10.0,  // Above tiles
        ),
        PlayerSprite,
    ));

    info!("Viewport setup complete: {}x{} at ({}, {})",
          viewport_width, viewport_height, viewport_x, viewport_y);
}

/// Sync player sprite position with game state
fn sync_player_sprite(
    game_state: Res<GameState>,
    mut query: Query<&mut Transform, With<PlayerSprite>>,
) {
    if !game_state.is_changed() {
        return;
    }

    for mut transform in &mut query {
        transform.translation.x = game_state.player_position.x as f32 * TILE_SIZE;
        transform.translation.y = -(game_state.player_position.y as f32 * TILE_SIZE);
    }
}

/// Sync camera position to follow player
fn sync_camera_to_player(
    game_state: Res<GameState>,
    mut query: Query<&mut Transform, With<GameCamera>>,
) {
    if !game_state.is_changed() {
        return;
    }

    for mut transform in &mut query {
        transform.translation.x = game_state.player_position.x as f32 * TILE_SIZE;
        transform.translation.y = -(game_state.player_position.y as f32 * TILE_SIZE);
    }
}

/// Sync entity sprites with world entities
fn sync_entity_sprites(
    mut commands: Commands,
    world_entities: Res<WorldEntities>,
    tileset: Option<Res<TilesetAtlas>>,
    mut existing_sprites: Query<(Entity, &EntitySprite, &mut Transform, &mut Sprite)>,
) {
    let Some(tileset) = tileset else { return };

    // Track which entity IDs we've seen
    let mut seen_ids = std::collections::HashSet::new();

    // Update existing sprites or spawn new ones
    for entity in world_entities.iter() {
        if !entity.visible {
            continue;
        }

        seen_ids.insert(entity.id);

        // Check if sprite already exists
        let mut found = false;
        for (_, entity_sprite, mut transform, _) in &mut existing_sprites {
            if entity_sprite.entity_id == entity.id {
                // Update position
                transform.translation.x = entity.position.x as f32 * TILE_SIZE;
                transform.translation.y = -(entity.position.y as f32 * TILE_SIZE);
                found = true;
                break;
            }
        }

        if !found {
            // Spawn new sprite for this entity
            let color = match entity.kind {
                EntityKind::Npc => bevy_color_from_ratatui(UiColors::NPC),
                EntityKind::Enemy => bevy_color_from_ratatui(UiColors::ENEMY),
                EntityKind::Item => bevy_color_from_ratatui(UiColors::ITEM),
                EntityKind::Interactable => bevy_color_from_ratatui(UiColors::SECONDARY),
            };

            // Use different sprite indices based on entity kind
            let sprite_index = match entity.kind {
                EntityKind::Npc => 241,      // Person icon
                EntityKind::Enemy => 261,    // Skull/enemy icon
                EntityKind::Item => 264,     // Diamond/item icon
                EntityKind::Interactable => 247, // Terminal icon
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
                    entity.position.x as f32 * TILE_SIZE,
                    -(entity.position.y as f32 * TILE_SIZE),
                    5.0,  // Above tiles, below player
                ),
                EntitySprite { entity_id: entity.id },
            ));
        }
    }

    // Despawn sprites for entities that no longer exist
    for (bevy_entity, entity_sprite, _, _) in &existing_sprites {
        if !seen_ids.contains(&entity_sprite.entity_id) {
            commands.entity(bevy_entity).despawn();
        }
    }
}

/// Convert ratatui Color to Bevy Color
fn bevy_color_from_ratatui(color: ratatui::style::Color) -> Color {
    match color {
        ratatui::style::Color::Rgb(r, g, b) => Color::srgb(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
        ),
        ratatui::style::Color::White => Color::WHITE,
        ratatui::style::Color::Black => Color::BLACK,
        ratatui::style::Color::Red => Color::srgb(1.0, 0.0, 0.0),
        ratatui::style::Color::Green => Color::srgb(0.0, 1.0, 0.0),
        ratatui::style::Color::Blue => Color::srgb(0.0, 0.0, 1.0),
        ratatui::style::Color::Yellow => Color::srgb(1.0, 1.0, 0.0),
        ratatui::style::Color::Cyan => Color::srgb(0.0, 1.0, 1.0),
        ratatui::style::Color::Magenta => Color::srgb(1.0, 0.0, 1.0),
        _ => Color::WHITE,
    }
}
