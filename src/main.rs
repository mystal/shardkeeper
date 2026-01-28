//! Shardkeeper - A TUI-styled RPG built with Bevy
//!
//! A windowed Bevy application with:
//! - Native Bevy 2D rendering for the game viewport (sprites, tilemap)
//! - bevy_tui_texture for ratatui-based UI panels rendered as GPU textures
//! - Cyberpunk sci-fi theme

mod combat;
mod debug;
mod entities;
mod map;
mod plugins;
mod state;
mod ui;

use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin, WindowResolution};
use bevy_tui_texture::prelude::*;

use debug::DebugPlugin;
use plugins::ShardkeeperPlugin;

fn main() -> AppExit {
    App::new()
        // Match panel background color exactly: RGB(20, 20, 25)
        .insert_resource(ClearColor(Color::srgb(
            20.0 / 255.0,  // 0.078
            20.0 / 255.0,  // 0.078
            25.0 / 255.0,  // 0.098
        )))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Shardkeeper".to_string(),
                resolution: WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        // CRITICAL: TerminalPlugin is required for bevy_tui_texture terminals to render
        .add_plugins(TerminalPlugin::display_only())
        .add_plugins(DebugPlugin)
        .add_plugins(ShardkeeperPlugin)
        .run()
}
