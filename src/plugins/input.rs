//! Input Plugin - Keyboard handling

use bevy::ecs::message::MessageReader;
use bevy::prelude::*;
use bevy_ratatui::event::KeyMessage;
use crossterm::event::{KeyCode, KeyEventKind};

use crate::entities::WorldEntities;
use crate::map::TileMap;
use crate::state::{GameState, InputMode};

/// Plugin for input handling
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, handle_input);
    }
}

/// Main input handling system
fn handle_input(
    mut messages: MessageReader<KeyMessage>,
    mut game_state: ResMut<GameState>,
    tile_map: Res<TileMap>,
    world_entities: Res<WorldEntities>,
) {
    for message in messages.read() {
        // Only handle key press events, not release or repeat
        if message.kind != KeyEventKind::Press {
            continue;
        }

        // Handle based on current input mode
        match game_state.input_mode {
            InputMode::Exploration => {
                handle_exploration_input(&message, &mut game_state, &tile_map, &world_entities)
            }
            InputMode::MenuNavigation => handle_menu_input(&message, &mut game_state),
            InputMode::Combat => handle_combat_input(&message, &mut game_state),
            InputMode::Dialogue => handle_dialogue_input(&message, &mut game_state),
        }
    }
}

/// Try to move the player in the given direction, checking for collision
fn try_move(game_state: &mut GameState, tile_map: &TileMap, world_entities: &WorldEntities, dx: i32, dy: i32) {
    let new_x = game_state.player_position.x + dx;
    let new_y = game_state.player_position.y + dy;
    let new_pos = bevy::prelude::IVec2::new(new_x, new_y);

    // Check tile collision and entity blocking
    if tile_map.is_passable(new_x, new_y) && !world_entities.is_blocked(new_pos) {
        game_state.player_position.x = new_x;
        game_state.player_position.y = new_y;
    }
}

/// Handle input in exploration mode
fn handle_exploration_input(event: &KeyMessage, game_state: &mut GameState, tile_map: &TileMap, world_entities: &WorldEntities) {
    // If any overlay is open, redirect to menu navigation
    if game_state.any_overlay_open() {
        handle_menu_input(event, game_state);
        return;
    }

    match event.code {
        // WASD movement with collision detection
        KeyCode::Char('w') | KeyCode::Char('W') => {
            try_move(game_state, tile_map, world_entities, 0, -1);
        }
        KeyCode::Char('a') | KeyCode::Char('A') => {
            try_move(game_state, tile_map, world_entities, -1, 0);
        }
        KeyCode::Char('s') | KeyCode::Char('S') => {
            try_move(game_state, tile_map, world_entities, 0, 1);
        }
        KeyCode::Char('d') | KeyCode::Char('D') => {
            try_move(game_state, tile_map, world_entities, 1, 0);
        }

        // Toggle overlays
        KeyCode::Char(' ') => {
            game_state.command_palette_open = !game_state.command_palette_open;
            if game_state.command_palette_open {
                game_state.input_mode = InputMode::MenuNavigation;
            }
        }
        KeyCode::Char('i') | KeyCode::Char('I') => {
            game_state.inventory_open = !game_state.inventory_open;
            if game_state.inventory_open {
                game_state.input_mode = InputMode::MenuNavigation;
            }
        }
        // C for Character stats panel
        KeyCode::Char('c') | KeyCode::Char('C') => {
            game_state.stats_panel_open = !game_state.stats_panel_open;
            if game_state.stats_panel_open {
                game_state.input_mode = InputMode::MenuNavigation;
            }
        }

        _ => {}
    }
}

/// Handle input in menu navigation mode
fn handle_menu_input(event: &KeyMessage, game_state: &mut GameState) {
    match event.code {
        // Close overlay with Escape
        KeyCode::Esc => {
            game_state.close_all_overlays();
            game_state.input_mode = InputMode::Exploration;
        }

        // Arrow key navigation
        KeyCode::Up => {
            if game_state.inventory_open && game_state.inventory_selection > 0 {
                game_state.inventory_selection -= 1;
            }
        }
        KeyCode::Down => {
            if game_state.inventory_open {
                game_state.inventory_selection += 1;
            }
        }
        KeyCode::Left => {
            if game_state.inventory_open {
                game_state.inventory_category = game_state.inventory_category.previous();
                game_state.inventory_selection = 0;
            }
        }
        KeyCode::Right => {
            if game_state.inventory_open {
                game_state.inventory_category = game_state.inventory_category.next();
                game_state.inventory_selection = 0;
            }
        }

        // Command palette shortcuts
        KeyCode::Char('i') | KeyCode::Char('I') => {
            if game_state.command_palette_open {
                game_state.command_palette_open = false;
                game_state.inventory_open = true;
            }
        }
        KeyCode::Char('c') | KeyCode::Char('C') => {
            if game_state.command_palette_open {
                game_state.command_palette_open = false;
                game_state.stats_panel_open = true;
            }
        }
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            // Will be handled by quit system
        }

        KeyCode::Enter => {
            // Confirm selection
        }

        _ => {}
    }
}

/// Handle input in combat mode
fn handle_combat_input(event: &KeyMessage, game_state: &mut GameState) {
    match event.code {
        KeyCode::Char('a') | KeyCode::Char('A') => {
            game_state.combat_action = crate::state::CombatAction::Attack;
        }
        KeyCode::Char('f') | KeyCode::Char('F') => {
            game_state.combat_action = crate::state::CombatAction::Flee;
        }
        KeyCode::Tab => {
            game_state.combat_target_index += 1;
        }
        KeyCode::Up => {
            game_state.combat_action = game_state.combat_action.previous_enabled();
        }
        KeyCode::Down => {
            game_state.combat_action = game_state.combat_action.next_enabled();
        }
        KeyCode::Esc => {
            // Can't escape combat by pressing Esc!
        }
        _ => {}
    }
}

/// Handle input in dialogue mode
fn handle_dialogue_input(event: &KeyMessage, game_state: &mut GameState) {
    match event.code {
        KeyCode::Up => {
            // Select previous dialogue option
        }
        KeyCode::Down => {
            // Select next dialogue option
        }
        KeyCode::Enter => {
            // Choose dialogue option
        }
        KeyCode::Esc => {
            game_state.input_mode = InputMode::Exploration;
        }
        _ => {}
    }
}
