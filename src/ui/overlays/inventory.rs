//! Inventory overlay

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::state::GameState;
use crate::ui::constants::{UiColors, UiStyles};

/// Render the inventory overlay to the full frame (for bevy_tui_texture)
pub fn render_inventory_overlay_to_frame(frame: &mut Frame, game_state: &GameState) {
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
        .title(Span::styled(" INVENTORY ", UiStyles::title()))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(UiColors::PANEL_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Category tabs
    let categories = crate::state::InventoryCategory::all();
    let tabs: Vec<Span> = categories
        .iter()
        .map(|cat| {
            if *cat == game_state.inventory_category {
                Span::styled(
                    format!(" {} ", cat.label()),
                    Style::default()
                        .fg(UiColors::PRIMARY)
                        .bg(UiColors::SELECTED),
                )
            } else {
                Span::styled(format!(" {} ", cat.label()), UiStyles::muted())
            }
        })
        .collect();

    let tabs_line = Line::from(tabs);
    let tabs_para = Paragraph::new(tabs_line);

    // Split inner area
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Category tabs
            Constraint::Length(1), // Separator
            Constraint::Min(3),    // Item list
            Constraint::Length(2), // Hints
        ])
        .split(inner);

    frame.render_widget(tabs_para, chunks[0]);

    // Separator
    let separator = Paragraph::new("─".repeat(chunks[1].width as usize))
        .style(Style::default().fg(UiColors::MUTED));
    frame.render_widget(separator, chunks[1]);

    // Placeholder items
    let items = vec![
        ("Plasma Pistol", "[E]"),
        ("Neural Interface", "[E]"),
        ("Stim Pack x3", ""),
        ("Junk Chip x12", ""),
    ];

    let item_lines: Vec<Line> = items
        .iter()
        .enumerate()
        .map(|(i, (name, tag))| {
            let style = if i == game_state.inventory_selection {
                UiStyles::selected()
            } else {
                Style::default()
            };

            let prefix = if i == game_state.inventory_selection {
                "> "
            } else {
                "  "
            };

            Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(*name, style),
                Span::styled(
                    format!(" {}", tag),
                    Style::default().fg(UiColors::OWN_TEAM),
                ),
            ])
        })
        .collect();

    let items_para = Paragraph::new(item_lines);
    frame.render_widget(items_para, chunks[2]);

    // Hints
    let hints = Line::from(vec![
        Span::styled("[←→] ", Style::default().fg(UiColors::PRIMARY)),
        Span::raw("Category  "),
        Span::styled("[↑↓] ", Style::default().fg(UiColors::PRIMARY)),
        Span::raw("Select  "),
        Span::styled("[E] ", Style::default().fg(UiColors::PRIMARY)),
        Span::raw("Equip"),
    ]);
    let hints_para = Paragraph::new(hints);
    frame.render_widget(hints_para, chunks[3]);
}

/// Render the inventory overlay (legacy - renders centered in frame)
pub fn render_inventory_overlay(frame: &mut Frame, game_state: &GameState) {
    let area = centered_rect(60, 70, frame.area());

    // Fill area with solid background color
    let bg_fill = Block::default().style(Style::default().bg(UiColors::PANEL_BG));
    frame.render_widget(bg_fill, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(UiStyles::border_active())
        .title(Span::styled(" INVENTORY ", UiStyles::title()))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(UiColors::SELECTED));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Category tabs
    let categories = crate::state::InventoryCategory::all();
    let tabs: Vec<Span> = categories
        .iter()
        .map(|cat| {
            if *cat == game_state.inventory_category {
                Span::styled(
                    format!(" {} ", cat.label()),
                    Style::default()
                        .fg(UiColors::PRIMARY)
                        .bg(UiColors::SELECTED),
                )
            } else {
                Span::styled(format!(" {} ", cat.label()), UiStyles::muted())
            }
        })
        .collect();

    let tabs_line = Line::from(tabs);
    let tabs_para = Paragraph::new(tabs_line);

    // Split inner area
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Category tabs
            Constraint::Length(1), // Separator
            Constraint::Min(3),    // Item list
            Constraint::Length(2), // Hints
        ])
        .split(inner);

    frame.render_widget(tabs_para, chunks[0]);

    // Separator
    let separator = Paragraph::new("─".repeat(chunks[1].width as usize))
        .style(Style::default().fg(UiColors::MUTED));
    frame.render_widget(separator, chunks[1]);

    // Placeholder items
    let items = vec![
        ("Plasma Pistol", "[E]"),
        ("Neural Interface", "[E]"),
        ("Stim Pack x3", ""),
        ("Junk Chip x12", ""),
    ];

    let item_lines: Vec<Line> = items
        .iter()
        .enumerate()
        .map(|(i, (name, tag))| {
            let style = if i == game_state.inventory_selection {
                UiStyles::selected()
            } else {
                Style::default()
            };

            let prefix = if i == game_state.inventory_selection {
                "> "
            } else {
                "  "
            };

            Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(*name, style),
                Span::styled(
                    format!(" {}", tag),
                    Style::default().fg(UiColors::OWN_TEAM),
                ),
            ])
        })
        .collect();

    let items_para = Paragraph::new(item_lines);
    frame.render_widget(items_para, chunks[2]);

    // Hints
    let hints = Line::from(vec![
        Span::styled("[←→] ", Style::default().fg(UiColors::PRIMARY)),
        Span::raw("Category  "),
        Span::styled("[↑↓] ", Style::default().fg(UiColors::PRIMARY)),
        Span::raw("Select  "),
        Span::styled("[E] ", Style::default().fg(UiColors::PRIMARY)),
        Span::raw("Equip"),
    ]);
    let hints_para = Paragraph::new(hints);
    frame.render_widget(hints_para, chunks[3]);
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
