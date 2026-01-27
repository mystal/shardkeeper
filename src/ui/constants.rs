//! UI color constants and styling for the cyberpunk theme
//! Adapted from pelyr (rebels-in-the-sky palette)

use ratatui::style::{Color, Modifier, Style};

/// Cyberpunk color palette
pub struct UiColors;

impl UiColors {
    /// Panel background color - matches ClearColor in main.rs
    /// RGB(20, 20, 25) for unified look with window background
    pub const PANEL_BG: Color = Color::Rgb(20, 20, 25);

    /// Hints bar background - slightly lighter than panel bg
    pub const HINTS_BG: Color = Color::Rgb(30, 30, 35);

    /// Selected/highlighted items background - Dark purple-gray
    pub const SELECTED: Color = Color::Rgb(69, 69, 87);

    /// Primary highlight color - Cyan-teal (used for borders, highlights)
    pub const HIGHLIGHT: Color = Color::Rgb(117, 214, 191);

    /// Player/own team color - Lime green
    pub const OWN_TEAM: Color = Color::Rgb(186, 224, 125);

    /// Network/online indicators - Pink-purple
    pub const NETWORK: Color = Color::Rgb(204, 143, 184);

    /// Shadow/subtle text - Off-white
    pub const SHADOW: Color = Color::Rgb(245, 255, 232);

    /// Error messages - Red
    pub const ERROR: Color = Color::Rgb(255, 102, 102);

    /// Warning messages - Yellow
    pub const WARNING: Color = Color::Rgb(255, 230, 102);

    /// Headers/titles - Light blue
    pub const HEADER: Color = Color::Rgb(153, 204, 255);

    /// Primary text color - Bright cyan
    pub const PRIMARY: Color = Color::Rgb(0, 255, 255);

    /// Secondary text color - Soft cyan
    pub const SECONDARY: Color = Color::Rgb(100, 200, 200);

    /// Muted text - Dark gray
    pub const MUTED: Color = Color::Rgb(100, 100, 100);

    /// System message color - Cyan
    pub const SYSTEM: Color = Color::Rgb(100, 220, 220);

    /// Room description color - White
    pub const ROOM: Color = Color::Rgb(230, 230, 230);

    // Stat colors for character stats panel
    /// Health bar color - Red
    pub const HEALTH: Color = Color::Rgb(255, 100, 100);
    /// Energy bar color - Blue
    pub const ENERGY: Color = Color::Rgb(100, 180, 255);
    /// Level indicator color - Gold
    pub const STAT_LEVEL: Color = Color::Rgb(255, 215, 0);
    /// Credits indicator color - Teal
    pub const STAT_CREDITS: Color = Color::Rgb(0, 255, 150);

    // Cyberpunk stat colors
    /// BODY stat color - Red-Orange
    pub const STAT_BODY: Color = Color::Rgb(255, 120, 80);
    /// REFLEX stat color - Lime Green
    pub const STAT_REFLEX: Color = Color::Rgb(150, 255, 100);
    /// TECH stat color - Cyan
    pub const STAT_TECH: Color = Color::Rgb(0, 255, 255);
    /// COOL stat color - Purple
    pub const STAT_COOL: Color = Color::Rgb(200, 100, 255);
    /// NEURAL stat color - Electric Blue
    pub const STAT_NEURAL: Color = Color::Rgb(100, 180, 255);
    /// BIOSCULPT stat color - Pink
    pub const STAT_BIOSCULPT: Color = Color::Rgb(255, 100, 200);

    // Combat UI colors
    /// Combat border - Dark red
    pub const COMBAT_BORDER: Color = Color::Rgb(180, 50, 50);
    /// Round indicator - Orange/gold
    pub const COMBAT_ROUND: Color = Color::Rgb(255, 150, 0);
    /// Targeted enemy border - Gold
    pub const COMBAT_TARGET: Color = Color::Yellow;
    /// Player actions in combat log - Cyan
    pub const COMBAT_PLAYER_ACTION: Color = Color::Cyan;
    /// Enemy actions in combat log - Light red
    pub const COMBAT_ENEMY_ACTION: Color = Color::Rgb(255, 120, 120);
    /// System messages in combat - Green
    pub const COMBAT_SYSTEM: Color = Color::Green;
    /// Disabled action - Dark gray
    pub const COMBAT_DISABLED: Color = Color::Rgb(80, 80, 80);

    // Viewport colors (1-bit aesthetic with accent)
    /// Floor tiles - Dark gray
    pub const TILE_FLOOR: Color = Color::Rgb(40, 40, 45);
    /// Wall tiles - Light gray
    pub const TILE_WALL: Color = Color::Rgb(180, 180, 190);
    /// Player character - Bright cyan
    pub const PLAYER: Color = Color::Rgb(0, 255, 255);
    /// NPC characters - Yellow
    pub const NPC: Color = Color::Rgb(255, 220, 100);
    /// Enemy characters - Red
    pub const ENEMY: Color = Color::Rgb(255, 80, 80);
    /// Items on ground - Green
    pub const ITEM: Color = Color::Rgb(100, 255, 150);
}

/// Pre-defined styles for common UI elements
pub struct UiStyles;

impl UiStyles {
    /// Style for panel borders
    pub fn border() -> Style {
        Style::default().fg(UiColors::HIGHLIGHT)
    }

    /// Style for active/selected borders
    pub fn border_active() -> Style {
        Style::default()
            .fg(UiColors::PRIMARY)
            .add_modifier(Modifier::BOLD)
    }

    /// Style for panel titles
    pub fn title() -> Style {
        Style::default()
            .fg(UiColors::HEADER)
            .add_modifier(Modifier::BOLD)
    }

    /// Style for selected items in lists
    pub fn selected() -> Style {
        Style::default()
            .bg(UiColors::SELECTED)
            .fg(UiColors::PRIMARY)
    }

    /// Style for highlighted text
    pub fn highlight() -> Style {
        Style::default()
            .fg(UiColors::HIGHLIGHT)
            .add_modifier(Modifier::BOLD)
    }

    /// Style for error messages
    pub fn error() -> Style {
        Style::default()
            .fg(UiColors::ERROR)
            .add_modifier(Modifier::BOLD)
    }

    /// Style for warning messages
    pub fn warning() -> Style {
        Style::default().fg(UiColors::WARNING)
    }

    /// Style for system messages
    pub fn system() -> Style {
        Style::default().fg(UiColors::SYSTEM)
    }

    /// Style for room descriptions
    pub fn room() -> Style {
        Style::default().fg(UiColors::ROOM)
    }

    /// Style for muted/dim text
    pub fn muted() -> Style {
        Style::default()
            .fg(UiColors::MUTED)
            .add_modifier(Modifier::DIM)
    }

    /// Style for health bars
    pub fn health_bar() -> Style {
        Style::default().fg(UiColors::HEALTH)
    }

    /// Style for energy bars
    pub fn energy_bar() -> Style {
        Style::default().fg(UiColors::ENERGY)
    }

    /// Style for combat borders
    pub fn combat_border() -> Style {
        Style::default()
            .fg(UiColors::COMBAT_BORDER)
            .add_modifier(Modifier::BOLD)
    }
}
