//! Main frame layout
//!
//! Layout structure:
//! ┌─────────────────────────────────────────────────────────────┐
//! │ SHARDKEEPER │ HP: ████████░░ 80/100 │ Sector: Nexus Hub    │ <- Status bar
//! ├────────────────────────────────────────────────┬────────────┤
//! │                                                │            │
//! │              VIEWPORT                          │  [INFO]    │
//! │         (1-bit game world)                     │            │
//! │                                                │  Enemies   │
//! │                                                │  Items     │
//! │                                                │  NPCs      │
//! │                                                │            │
//! ├────────────────────────────────────────────────┴────────────┤
//! │ [WASD] Move  [Space] Menu  [I] Inventory  [S] Stats        │ <- Hints
//! └─────────────────────────────────────────────────────────────┘

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::state::{GameState, InputMode};

use super::constants::{UiColors, UiStyles};

/// Layout areas returned by compute_layout
pub struct LayoutAreas {
    pub status_bar: Rect,
    pub viewport: Rect,
    pub info_panel: Rect,
    pub hints_bar: Rect,
}

/// Compute the main layout areas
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

/// Render the main UI layout (without viewport - that's handled separately)
pub fn render_main_layout(frame: &mut Frame, game_state: &GameState) {
    let areas = compute_layout(frame.area());

    render_status_bar(frame, areas.status_bar, game_state);
    // Viewport is rendered separately with the TileMap
    render_info_panel(frame, areas.info_panel, game_state);
    render_hints_bar(frame, areas.hints_bar, game_state);
}

/// Render the status bar
fn render_status_bar(frame: &mut Frame, area: Rect, game_state: &GameState) {
    let stats = &game_state.player_stats;

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border())
        .style(Style::default().bg(Color::Rgb(20, 20, 25)));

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
        .gauge_style(Style::default().fg(UiColors::HEALTH).bg(Color::Rgb(40, 40, 45)))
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

/// Render the info panel
fn render_info_panel(frame: &mut Frame, area: Rect, game_state: &GameState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border())
        .title(Span::styled(" Info ", UiStyles::title()))
        .style(Style::default().bg(Color::Rgb(20, 20, 25)));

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

/// Render the hints bar
fn render_hints_bar(frame: &mut Frame, area: Rect, game_state: &GameState) {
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
        .style(Style::default().bg(Color::Rgb(30, 30, 35)));

    frame.render_widget(paragraph, area);
}
