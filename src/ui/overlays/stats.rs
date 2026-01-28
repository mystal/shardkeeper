//! Stats panel overlay

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, Paragraph},
    Frame,
};

use crate::state::GameState;
use crate::ui::constants::{UiColors, UiStyles};

/// Render the stats overlay to the full frame (for bevy_tui_texture)
pub fn render_stats_overlay_to_frame(frame: &mut Frame, game_state: &GameState) {
    let area = frame.area();

    // Clear then fill with spaces to ensure background color is painted to all cells
    frame.render_widget(Clear, area);
    let lines: Vec<Line> = (0..area.height)
        .map(|_| Line::from(" ".repeat(area.width as usize)))
        .collect();
    let bg_fill = Paragraph::new(lines).style(Style::default().bg(UiColors::PANEL_BG));
    frame.render_widget(bg_fill, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border_active())
        .title(Span::styled(" CHARACTER STATS ", UiStyles::title()))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(UiColors::PANEL_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let stats = &game_state.player_stats;

    // Split inner area into rows for stats
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Level
            Constraint::Length(1), // Credits
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // Health label
            Constraint::Length(1), // Health gauge
            Constraint::Length(1), // Energy label
            Constraint::Length(1), // Energy gauge
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // BODY
            Constraint::Length(1), // REFLEX
            Constraint::Length(1), // TECH
            Constraint::Length(1), // COOL
            Constraint::Length(1), // NEURAL
            Constraint::Length(1), // BIOSCULPT
            Constraint::Min(0),    // Remaining
        ])
        .split(inner);

    // Level and Credits
    frame.render_widget(
        Paragraph::new(stat_line("Level", format!("{}", stats.level), UiColors::STAT_LEVEL)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(stat_line("Credits", format!("{}cr", stats.credits), UiColors::STAT_CREDITS)),
        chunks[1],
    );

    // Health gauge
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled("Health", Style::default().fg(UiColors::SECONDARY)))),
        chunks[3],
    );
    let health_ratio = stats.health as f64 / stats.max_health as f64;
    let health_gauge = Gauge::default()
        .ratio(health_ratio)
        .gauge_style(Style::default().fg(UiColors::HEALTH).bg(UiColors::HINTS_BG))
        .label(format!("{}/{}", stats.health, stats.max_health));
    frame.render_widget(health_gauge, chunks[4]);

    // Energy gauge
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled("Energy", Style::default().fg(UiColors::SECONDARY)))),
        chunks[5],
    );
    let energy_ratio = stats.energy as f64 / stats.max_energy as f64;
    let energy_gauge = Gauge::default()
        .ratio(energy_ratio)
        .gauge_style(Style::default().fg(UiColors::ENERGY).bg(UiColors::HINTS_BG))
        .label(format!("{}/{}", stats.energy, stats.max_energy));
    frame.render_widget(energy_gauge, chunks[6]);

    // Attribute stats
    frame.render_widget(
        Paragraph::new(stat_line("BODY", format!("{}", stats.body), UiColors::STAT_BODY)),
        chunks[8],
    );
    frame.render_widget(
        Paragraph::new(stat_line("REFLEX", format!("{}", stats.reflex), UiColors::STAT_REFLEX)),
        chunks[9],
    );
    frame.render_widget(
        Paragraph::new(stat_line("TECH", format!("{}", stats.tech), UiColors::STAT_TECH)),
        chunks[10],
    );
    frame.render_widget(
        Paragraph::new(stat_line("COOL", format!("{}", stats.cool), UiColors::STAT_COOL)),
        chunks[11],
    );
    frame.render_widget(
        Paragraph::new(stat_line("NEURAL", format!("{}", stats.neural), UiColors::STAT_NEURAL)),
        chunks[12],
    );
    frame.render_widget(
        Paragraph::new(stat_line("BIOSCULPT", format!("{}", stats.biosculpt), UiColors::STAT_BIOSCULPT)),
        chunks[13],
    );
}

/// Render the stats overlay (legacy - renders centered in frame)
pub fn render_stats_overlay(frame: &mut Frame, game_state: &GameState) {
    let area = centered_rect(50, 70, frame.area());

    // Fill area with solid background color
    let bg_fill = Block::default().style(Style::default().bg(UiColors::PANEL_BG));
    frame.render_widget(bg_fill, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border_active())
        .title(Span::styled(" CHARACTER STATS ", UiStyles::title()))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(UiColors::SELECTED));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let stats = &game_state.player_stats;

    // Split inner area into rows for stats
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Level
            Constraint::Length(1), // Credits
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // Health label
            Constraint::Length(1), // Health gauge
            Constraint::Length(1), // Energy label
            Constraint::Length(1), // Energy gauge
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // BODY
            Constraint::Length(1), // REFLEX
            Constraint::Length(1), // TECH
            Constraint::Length(1), // COOL
            Constraint::Length(1), // NEURAL
            Constraint::Length(1), // BIOSCULPT
            Constraint::Min(0),    // Remaining
        ])
        .split(inner);

    // Level and Credits
    frame.render_widget(
        Paragraph::new(stat_line("Level", format!("{}", stats.level), UiColors::STAT_LEVEL)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(stat_line("Credits", format!("{}cr", stats.credits), UiColors::STAT_CREDITS)),
        chunks[1],
    );

    // Health gauge
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled("Health", Style::default().fg(UiColors::SECONDARY)))),
        chunks[3],
    );
    let health_ratio = stats.health as f64 / stats.max_health as f64;
    let health_gauge = Gauge::default()
        .ratio(health_ratio)
        .gauge_style(Style::default().fg(UiColors::HEALTH).bg(UiColors::HINTS_BG))
        .label(format!("{}/{}", stats.health, stats.max_health));
    frame.render_widget(health_gauge, chunks[4]);

    // Energy gauge
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled("Energy", Style::default().fg(UiColors::SECONDARY)))),
        chunks[5],
    );
    let energy_ratio = stats.energy as f64 / stats.max_energy as f64;
    let energy_gauge = Gauge::default()
        .ratio(energy_ratio)
        .gauge_style(Style::default().fg(UiColors::ENERGY).bg(UiColors::HINTS_BG))
        .label(format!("{}/{}", stats.energy, stats.max_energy));
    frame.render_widget(energy_gauge, chunks[6]);

    // Attribute stats
    frame.render_widget(
        Paragraph::new(stat_line("BODY", format!("{}", stats.body), UiColors::STAT_BODY)),
        chunks[8],
    );
    frame.render_widget(
        Paragraph::new(stat_line("REFLEX", format!("{}", stats.reflex), UiColors::STAT_REFLEX)),
        chunks[9],
    );
    frame.render_widget(
        Paragraph::new(stat_line("TECH", format!("{}", stats.tech), UiColors::STAT_TECH)),
        chunks[10],
    );
    frame.render_widget(
        Paragraph::new(stat_line("COOL", format!("{}", stats.cool), UiColors::STAT_COOL)),
        chunks[11],
    );
    frame.render_widget(
        Paragraph::new(stat_line("NEURAL", format!("{}", stats.neural), UiColors::STAT_NEURAL)),
        chunks[12],
    );
    frame.render_widget(
        Paragraph::new(stat_line("BIOSCULPT", format!("{}", stats.biosculpt), UiColors::STAT_BIOSCULPT)),
        chunks[13],
    );
}

fn stat_line(name: &str, value: String, color: ratatui::style::Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{:12}", name), Style::default().fg(UiColors::SECONDARY)),
        Span::styled(value, Style::default().fg(color)),
    ])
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
