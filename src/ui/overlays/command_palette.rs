//! Command palette overlay

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::state::GameState;
use crate::ui::constants::{UiColors, UiStyles};

/// Render the command palette
pub fn render_command_palette(frame: &mut Frame, _game_state: &GameState) {
    let area = centered_rect(40, 40, frame.area());

    // Clear the background
    frame.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border_active())
        .title(Span::styled(" COMMANDS ", UiStyles::title()))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(UiColors::SELECTED));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let commands = vec![
        ("I", "Inventory"),
        ("C", "Character"),
        ("M", "Map"),
        ("L", "Log"),
        ("H", "Help"),
        ("Q", "Quit"),
    ];

    let lines: Vec<Line> = commands
        .iter()
        .map(|(key, label)| {
            Line::from(vec![
                Span::styled(format!(" [{}] ", key), Style::default().fg(UiColors::PRIMARY)),
                Span::raw(*label),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, inner);
}

/// Helper to create a centered rect
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
