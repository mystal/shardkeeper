//! Main frame layout and rendering functions
//!
//! Provides standalone render functions for TUI panels that work with
//! bevy_tui_texture's Frame type.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::state::{GameState, InputMode};

use super::constants::{UiColors, UiStyles};

/// Render the status bar to a frame
pub fn render_status_bar_to_frame(frame: &mut Frame, game_state: &GameState) {
    let area = frame.area();
    let stats = &game_state.player_stats;

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border())
        .style(Style::default().bg(UiColors::PANEL_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split the inner area horizontally
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(14),  // Title
            Constraint::Length(1),   // Separator
            Constraint::Length(5),   // HP label
            Constraint::Length(15),  // HP gauge
            Constraint::Length(1),   // Separator
            Constraint::Length(9),   // Sector label
            Constraint::Min(0),      // Sector name
        ])
        .split(inner);

    // Title
    frame.render_widget(
        Paragraph::new(Span::styled(" SHARDKEEPER ", UiStyles::title())),
        chunks[0],
    );

    // Separator
    frame.render_widget(Paragraph::new("|"), chunks[1]);

    // HP label
    frame.render_widget(Paragraph::new(" HP: "), chunks[2]);

    // HP gauge
    let health_ratio = stats.health as f64 / stats.max_health as f64;
    let health_gauge = Gauge::default()
        .ratio(health_ratio)
        .gauge_style(Style::default().fg(UiColors::HEALTH).bg(UiColors::HINTS_BG))
        .label(format!("{}/{}", stats.health, stats.max_health));
    frame.render_widget(health_gauge, chunks[3]);

    // Separator
    frame.render_widget(Paragraph::new("|"), chunks[4]);

    // Sector label
    frame.render_widget(Paragraph::new(" Sector: "), chunks[5]);

    // Sector name
    frame.render_widget(
        Paragraph::new(Span::styled(
            &game_state.current_sector,
            Style::default().fg(UiColors::SECONDARY),
        )),
        chunks[6],
    );
}

/// Render the info panel to a frame
pub fn render_info_panel_to_frame(frame: &mut Frame, game_state: &GameState) {
    let area = frame.area();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border())
        .title(Span::styled(" Info ", UiStyles::title()))
        .style(Style::default().bg(UiColors::PANEL_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Show some basic info
    let lines = vec![
        Line::from(Span::styled("Position:", UiStyles::system())),
        Line::from(format!(
            "  ({}, {})",
            game_state.player_position.x, game_state.player_position.y
        )),
        Line::from(""),
        Line::from(Span::styled("Mode:", UiStyles::system())),
        Line::from(format!("  {:?}", game_state.input_mode)),
    ];

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}

/// Render the hints bar to a frame
pub fn render_hints_bar_to_frame(frame: &mut Frame, game_state: &GameState) {
    let area = frame.area();

    // Fill background with top border for visibility
    let bg_block = Block::default()
        .borders(Borders::TOP)
        .border_style(UiStyles::border())
        .style(Style::default().bg(UiColors::HINTS_BG));
    frame.render_widget(bg_block, area);

    let hints = match game_state.input_mode {
        InputMode::Exploration => {
            vec![
                Span::styled(" [WASD] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Move  "),
                Span::styled("[Space] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Menu  "),
                Span::styled("[I] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Inventory  "),
                Span::styled("[C] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Character"),
            ]
        }
        InputMode::MenuNavigation => {
            vec![
                Span::styled(" [↑↓] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Select  "),
                Span::styled("[Enter] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Confirm  "),
                Span::styled("[Esc] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Close"),
            ]
        }
        InputMode::Combat => {
            vec![
                Span::styled(" [A] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Attack  "),
                Span::styled("[F] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Flee  "),
                Span::styled("[Tab] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Target"),
            ]
        }
        InputMode::Dialogue => {
            vec![
                Span::styled(" [↑↓] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Select  "),
                Span::styled("[Enter] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Choose  "),
                Span::styled("[Esc] ", Style::default().fg(UiColors::PRIMARY)),
                Span::raw("Exit"),
            ]
        }
    };

    let line = Line::from(hints);
    let paragraph = Paragraph::new(line)
        .style(Style::default().bg(UiColors::HINTS_BG));

    frame.render_widget(paragraph, area);
}

// Legacy layout structures for compatibility (can be removed if not needed)

/// Layout areas returned by compute_layout
pub struct LayoutAreas {
    pub status_bar: Rect,
    pub viewport: Rect,
    pub info_panel: Rect,
    pub hints_bar: Rect,
}

/// Compute the main layout areas (legacy - kept for reference)
pub fn compute_layout(area: Rect) -> LayoutAreas {
    // Vertical split: status bar (3) | main (fill) | hints (1)
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Status bar
            Constraint::Min(10),   // Main content
            Constraint::Length(1), // Hints bar
        ])
        .split(area);

    // Horizontal split of main area: viewport | info panel
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(40),     // Viewport (flexible)
            Constraint::Length(22),  // Info panel (fixed width)
        ])
        .split(vertical[1]);

    LayoutAreas {
        status_bar: vertical[0],
        viewport: horizontal[0],
        info_panel: horizontal[1],
        hints_bar: vertical[2],
    }
}

/// Render the main UI layout (legacy - kept for reference)
#[allow(dead_code)]
pub fn render_main_layout(frame: &mut Frame, game_state: &GameState) {
    let _areas = compute_layout(frame.area());

    render_status_bar_to_frame(frame, game_state);
    render_info_panel_to_frame(frame, game_state);
    render_hints_bar_to_frame(frame, game_state);
}
