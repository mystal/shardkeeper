//! UI Plugin - Ratatui rendering

use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::prelude::*;
use bevy_ratatui::event::KeyMessage;
use bevy_ratatui::RatatuiContext;
use bevy_ratatui_camera::RatatuiCameraWidget;
use crossterm::event::KeyCode;
use ratatui::widgets::{Block, Borders, Widget};
use ratatui::text::Span;
use ratatui::style::Style;

use crate::state::GameState;
use crate::ui::{
    compute_layout, render_main_layout, UiStyles,
    overlays::{render_command_palette, render_inventory_overlay, render_stats_overlay},
};

/// Plugin for Ratatui UI rendering
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (render_ui, handle_quit));
    }
}

/// Main UI rendering system
fn render_ui(
    mut context: ResMut<RatatuiContext>,
    game_state: Res<GameState>,
    camera_widget: Option<Single<&mut RatatuiCameraWidget>>,
) {
    context
        .draw(|frame| {
            let areas = compute_layout(frame.area());

            // Render main layout (status bar, info panel, hints)
            render_main_layout(frame, &game_state);

            // Render the viewport border (keep existing styling)
            let viewport_block = Block::default()
                .borders(Borders::ALL)
                .border_style(UiStyles::border())
                .title(Span::styled(" Viewport ", UiStyles::title()))
                .style(Style::default().bg(ratatui::style::Color::Rgb(15, 15, 20)));

            let inner = viewport_block.inner(areas.viewport);
            frame.render_widget(viewport_block, areas.viewport);

            // Render camera widget (sprite output) if available
            if let Some(widget) = camera_widget {
                widget.into_inner().render(inner, frame.buffer_mut());
            }

            // Render overlays on top
            if game_state.command_palette_open {
                render_command_palette(frame, &game_state);
            }

            if game_state.inventory_open {
                render_inventory_overlay(frame, &game_state);
            }

            if game_state.stats_panel_open {
                render_stats_overlay(frame, &game_state);
            }
        })
        .expect("Failed to draw to terminal");
}

/// Handle quit key (Ctrl+C or Q when not in input mode)
fn handle_quit(mut messages: MessageReader<KeyMessage>, mut exit: MessageWriter<AppExit>) {
    for message in messages.read() {
        // Ctrl+C always quits
        if message.code == KeyCode::Char('c')
            && message.modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
        {
            exit.write(AppExit::Success);
        }
    }
}
