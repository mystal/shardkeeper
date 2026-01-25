//! Input mode determines how keyboard input is interpreted

/// Input mode within the game
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputMode {
    /// WASD moves player, arrows navigate UI
    #[default]
    Exploration,
    /// Arrow keys only (popup focused)
    MenuNavigation,
    /// Combat-specific controls
    Combat,
    /// NPC dialogue
    Dialogue,
}
