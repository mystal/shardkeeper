//! Shardkeeper - A TUI RPG built with Bevy + Ratatui
//!
//! A terminal-based single-player RPG featuring:
//! - 1-bit viewport for exploring the game world
//! - Overlay panels for combat, inventory, stats
//! - Map loading from bevy_map_editor
//! - Cyberpunk sci-fi theme

mod entities;
mod map;
mod plugins;
mod state;
mod ui;

use std::time::Duration;

use bevy::app::ScheduleRunnerPlugin;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::winit::WinitPlugin;
use bevy_ratatui::RatatuiPlugins;
use bevy_ratatui_camera::RatatuiCameraPlugin;

use plugins::ShardkeeperPlugin;

fn main() -> AppExit {
    App::new()
        // DefaultPlugins without window (for TUI rendering)
        .add_plugins(
            DefaultPlugins
                .build()
                .disable::<WinitPlugin>()
                .disable::<LogPlugin>(),
        )
        // Schedule runner for TUI loop (30 FPS)
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 30.0,
        )))
        // Ratatui terminal integration
        .add_plugins(RatatuiPlugins::default())
        // Ratatui camera for sprite rendering to terminal
        .add_plugins(RatatuiCameraPlugin)
        // Game plugins
        .add_plugins(ShardkeeperPlugin)
        .run()
}
