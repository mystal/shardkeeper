//! Input Plugin - Native Bevy keyboard handling
//!
//! Uses ButtonInput<KeyCode> for keyboard input instead of crossterm/bevy_ratatui.

use bevy::prelude::*;
use bevy::ecs::message::MessageWriter;

use crate::combat::{self, CombatLogKind, Enemy};
use crate::entities::{EntityKind, WorldEntities};
use crate::map::TileMap;
use crate::state::{CombatAction, GameState, InputMode};

/// Plugin for input handling
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (handle_input, handle_quit));
    }
}

/// Try to move the player in the given direction, checking for collision
fn try_move(game_state: &mut GameState, tile_map: &TileMap, world_entities: &WorldEntities, dx: i32, dy: i32) {
    let new_x = game_state.player_position.x + dx;
    let new_y = game_state.player_position.y + dy;
    let new_pos = IVec2::new(new_x, new_y);

    // Check tile collision and entity blocking
    if tile_map.is_passable(new_x, new_y) && !world_entities.is_blocked(new_pos) {
        game_state.player_position.x = new_x;
        game_state.player_position.y = new_y;
    }
}

/// Main input handling system using native Bevy input
fn handle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<GameState>,
    tile_map: Res<TileMap>,
    world_entities: Res<WorldEntities>,
) {
    // Handle based on current input mode
    match game_state.input_mode {
        InputMode::Exploration => {
            handle_exploration_input(&keyboard, &mut game_state, &tile_map, &world_entities);
        }
        InputMode::MenuNavigation => {
            handle_menu_input(&keyboard, &mut game_state);
        }
        InputMode::Combat => {
            handle_combat_input(&keyboard, &mut game_state);
        }
        InputMode::Dialogue => {
            handle_dialogue_input(&keyboard, &mut game_state);
        }
    }
}

/// Handle input in exploration mode
fn handle_exploration_input(
    keyboard: &Res<ButtonInput<KeyCode>>,
    game_state: &mut GameState,
    tile_map: &TileMap,
    world_entities: &WorldEntities,
) {
    // If any overlay is open, redirect to menu navigation
    if game_state.any_overlay_open() {
        handle_menu_input(keyboard, game_state);
        return;
    }

    // WASD movement
    if keyboard.just_pressed(KeyCode::KeyW) {
        try_move(game_state, tile_map, world_entities, 0, -1);
    }
    if keyboard.just_pressed(KeyCode::KeyA) {
        try_move(game_state, tile_map, world_entities, -1, 0);
    }
    if keyboard.just_pressed(KeyCode::KeyS) {
        try_move(game_state, tile_map, world_entities, 0, 1);
    }
    if keyboard.just_pressed(KeyCode::KeyD) {
        try_move(game_state, tile_map, world_entities, 1, 0);
    }

    // Arrow keys also work for movement
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        try_move(game_state, tile_map, world_entities, 0, -1);
    }
    if keyboard.just_pressed(KeyCode::ArrowLeft) {
        try_move(game_state, tile_map, world_entities, -1, 0);
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        try_move(game_state, tile_map, world_entities, 0, 1);
    }
    if keyboard.just_pressed(KeyCode::ArrowRight) {
        try_move(game_state, tile_map, world_entities, 1, 0);
    }

    // Toggle overlays
    if keyboard.just_pressed(KeyCode::Space) {
        game_state.command_palette_open = !game_state.command_palette_open;
        if game_state.command_palette_open {
            game_state.input_mode = InputMode::MenuNavigation;
        }
    }
    if keyboard.just_pressed(KeyCode::KeyI) {
        game_state.inventory_open = !game_state.inventory_open;
        if game_state.inventory_open {
            game_state.input_mode = InputMode::MenuNavigation;
        }
    }
    if keyboard.just_pressed(KeyCode::KeyC) {
        game_state.stats_panel_open = !game_state.stats_panel_open;
        if game_state.stats_panel_open {
            game_state.input_mode = InputMode::MenuNavigation;
        }
    }
}

/// Handle input in menu navigation mode
fn handle_menu_input(keyboard: &Res<ButtonInput<KeyCode>>, game_state: &mut GameState) {
    // Close overlay with Escape
    if keyboard.just_pressed(KeyCode::Escape) {
        game_state.close_all_overlays();
        game_state.input_mode = InputMode::Exploration;
    }

    // Arrow key navigation
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        if game_state.inventory_open && game_state.inventory_selection > 0 {
            game_state.inventory_selection -= 1;
        }
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        if game_state.inventory_open {
            game_state.inventory_selection += 1;
        }
    }
    if keyboard.just_pressed(KeyCode::ArrowLeft) {
        if game_state.inventory_open {
            game_state.inventory_category = game_state.inventory_category.previous();
            game_state.inventory_selection = 0;
        }
    }
    if keyboard.just_pressed(KeyCode::ArrowRight) {
        if game_state.inventory_open {
            game_state.inventory_category = game_state.inventory_category.next();
            game_state.inventory_selection = 0;
        }
    }

    // Command palette shortcuts
    if keyboard.just_pressed(KeyCode::KeyI) {
        if game_state.command_palette_open {
            game_state.command_palette_open = false;
            game_state.inventory_open = true;
        }
    }
    if keyboard.just_pressed(KeyCode::KeyC) {
        if game_state.command_palette_open {
            game_state.command_palette_open = false;
            game_state.stats_panel_open = true;
        }
    }

    // Enter to confirm
    if keyboard.just_pressed(KeyCode::Enter) {
        // Confirm selection (TODO: implement selection actions)
    }
}

/// Handle input in combat mode
fn handle_combat_input(keyboard: &Res<ButtonInput<KeyCode>>, game_state: &mut GameState) {
    if keyboard.just_pressed(KeyCode::KeyA) {
        game_state.combat_action = CombatAction::Attack;
    }
    if keyboard.just_pressed(KeyCode::KeyF) {
        game_state.combat_action = CombatAction::Flee;
    }
    if keyboard.just_pressed(KeyCode::Tab) {
        game_state.combat_target_index += 1;
    }
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        game_state.combat_action = game_state.combat_action.previous_enabled();
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        game_state.combat_action = game_state.combat_action.next_enabled();
    }
    // Can't escape combat by pressing Esc!
}

/// Handle input in dialogue mode
fn handle_dialogue_input(keyboard: &Res<ButtonInput<KeyCode>>, game_state: &mut GameState) {
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        // Select previous dialogue option
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        // Select next dialogue option
    }
    if keyboard.just_pressed(KeyCode::Enter) {
        // Choose dialogue option
    }
    if keyboard.just_pressed(KeyCode::Escape) {
        game_state.input_mode = InputMode::Exploration;
    }
}

/// Handle quit key (Ctrl+Q or closing window)
fn handle_quit(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    // Ctrl+Q to quit (in a windowed app, closing the window also works)
    if keyboard.pressed(KeyCode::ControlLeft) && keyboard.just_pressed(KeyCode::KeyQ) {
        exit.write(AppExit::Success);
    }
}
