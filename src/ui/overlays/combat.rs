//! Combat overlay - Full-screen FF-style combat UI
//!
//! TODO: This is a placeholder until the combat system is fully implemented.

use ratatui::{
    layout::Alignment,
    style::Style,
    text::Span,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::state::GameState;
use crate::ui::constants::{UiColors, UiStyles};

/// Render the full-screen combat overlay
pub fn render_combat_overlay_to_frame(frame: &mut Frame, game_state: &GameState) {
    let area = frame.area();

    // Fill entire area with solid background color (no Clear - it makes cells transparent)
    let bg_fill = Block::default().style(Style::default().bg(UiColors::PANEL_BG));
    frame.render_widget(bg_fill, area);

    // Get combat session
    let combat_session = match &game_state.active_combat {
        Some(c) => c,
        None => return,
    };

    // Main combat border with round indicator
    let title = format!(" COMBAT - ROUND {} ", combat_session.round);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border_active())
        .title(Span::styled(title, UiStyles::title()))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(UiColors::PANEL_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Placeholder content showing combat info
    let content = format!(
        "Fighting: {}\nEnemy HP: {}/{}\n\nPress [A] to Attack\nPress [F] to Flee",
        combat_session.enemy_name,
        combat_session.enemy_health,
        combat_session.enemy_max_health
    );

    let paragraph = Paragraph::new(content)
        .style(Style::default().fg(UiColors::SECONDARY));
    frame.render_widget(paragraph, inner);
}
