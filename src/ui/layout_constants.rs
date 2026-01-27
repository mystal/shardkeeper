//! Shared layout constants for consistent pixel positioning
//!
//! These hardcoded pixel values are used by both the TUI panel system
//! and the viewport system to ensure panels and the game viewport
//! align correctly without gaps or overlaps.
//!
//! Font: JetBrains Mono at 16px size = 7px wide × 16px tall

/// Standard character width for calculations (JetBrains Mono 16px)
pub const CHAR_WIDTH_PX: f32 = 7.0;

/// Standard character height for calculations (pixels)
pub const CHAR_HEIGHT_PX: f32 = 16.0;

/// Number of rows in the status bar
pub const STATUS_BAR_ROWS: u16 = 3;

/// Number of rows in the hints bar
pub const HINTS_BAR_ROWS: u16 = 1;

/// Number of columns in the info panel
pub const INFO_PANEL_COLS: u16 = 25;

/// Status bar height in pixels (3 rows × 16px)
pub const STATUS_BAR_HEIGHT_PX: u32 = (STATUS_BAR_ROWS as u32) * (CHAR_HEIGHT_PX as u32);

/// Hints bar height in pixels (1 row × 16px)
pub const HINTS_BAR_HEIGHT_PX: u32 = (HINTS_BAR_ROWS as u32) * (CHAR_HEIGHT_PX as u32);

/// Info panel width in pixels (25 cols × 7px = 175px)
pub const INFO_PANEL_WIDTH_PX: u32 = (INFO_PANEL_COLS as u32) * (CHAR_WIDTH_PX as u32);
