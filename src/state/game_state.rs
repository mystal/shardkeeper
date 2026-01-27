//! Main game state resource

use bevy::prelude::*;

use super::InputMode;
use crate::combat::{CombatState, CombatResult};

/// Inventory popup category filter
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InventoryCategory {
    #[default]
    All,
    Weapons,
    Cyberware,
    Consumables,
    Junk,
}

impl InventoryCategory {
    pub fn all() -> &'static [InventoryCategory] {
        &[
            InventoryCategory::All,
            InventoryCategory::Weapons,
            InventoryCategory::Cyberware,
            InventoryCategory::Consumables,
            InventoryCategory::Junk,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            InventoryCategory::All => "All",
            InventoryCategory::Weapons => "Weapons",
            InventoryCategory::Cyberware => "Cyberware",
            InventoryCategory::Consumables => "Consumables",
            InventoryCategory::Junk => "Junk",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::All => Self::Weapons,
            Self::Weapons => Self::Cyberware,
            Self::Cyberware => Self::Consumables,
            Self::Consumables => Self::Junk,
            Self::Junk => Self::All,
        }
    }

    pub fn previous(&self) -> Self {
        match self {
            Self::All => Self::Junk,
            Self::Weapons => Self::All,
            Self::Cyberware => Self::Weapons,
            Self::Consumables => Self::Cyberware,
            Self::Junk => Self::Consumables,
        }
    }
}

/// Combat action menu selection
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CombatAction {
    #[default]
    Attack,
    Flee,
    Inventory,
    Skills,
    Cyberkinesis,
    Stats,
}

impl CombatAction {
    pub fn all() -> &'static [CombatAction] {
        &[
            CombatAction::Attack,
            CombatAction::Flee,
            CombatAction::Inventory,
            CombatAction::Skills,
            CombatAction::Cyberkinesis,
            CombatAction::Stats,
        ]
    }

    pub fn is_enabled(&self) -> bool {
        !matches!(self, CombatAction::Skills | CombatAction::Cyberkinesis)
    }

    pub fn label(&self) -> &'static str {
        match self {
            CombatAction::Attack => "Attack",
            CombatAction::Flee => "Flee",
            CombatAction::Inventory => "Inventory",
            CombatAction::Skills => "Skills",
            CombatAction::Cyberkinesis => "Cyberkinesis",
            CombatAction::Stats => "Stats",
        }
    }

    pub fn shortcut(&self) -> char {
        match self {
            CombatAction::Attack => 'A',
            CombatAction::Flee => 'F',
            CombatAction::Inventory => 'I',
            CombatAction::Skills => 'K',
            CombatAction::Cyberkinesis => 'C',
            CombatAction::Stats => 'S',
        }
    }

    pub fn next(&self) -> Self {
        let all = Self::all();
        let current_idx = all.iter().position(|a| a == self).unwrap_or(0);
        let next_idx = (current_idx + 1) % all.len();
        all[next_idx]
    }

    pub fn previous(&self) -> Self {
        let all = Self::all();
        let current_idx = all.iter().position(|a| a == self).unwrap_or(0);
        let prev_idx = if current_idx == 0 {
            all.len() - 1
        } else {
            current_idx - 1
        };
        all[prev_idx]
    }

    /// Skip to next enabled action
    pub fn next_enabled(&self) -> Self {
        let mut next = self.next();
        while !next.is_enabled() && next != *self {
            next = next.next();
        }
        next
    }

    /// Skip to previous enabled action
    pub fn previous_enabled(&self) -> Self {
        let mut prev = self.previous();
        while !prev.is_enabled() && prev != *self {
            prev = prev.previous();
        }
        prev
    }
}

/// Player stats
#[derive(Clone, Debug, Default)]
pub struct PlayerStats {
    pub level: i32,
    pub experience: i64,
    pub credits: i64,
    pub health: i32,
    pub max_health: i32,
    pub energy: i32,
    pub max_energy: i32,
    pub body: i32,
    pub reflex: i32,
    pub tech: i32,
    pub cool: i32,
    pub neural: i32,
    pub biosculpt: i32,
}

impl PlayerStats {
    pub fn new() -> Self {
        Self {
            level: 1,
            experience: 0,
            credits: 100,
            health: 100,
            max_health: 100,
            energy: 50,
            max_energy: 50,
            body: 5,
            reflex: 5,
            tech: 5,
            cool: 5,
            neural: 5,
            biosculpt: 5,
        }
    }
}

/// Combat session data
#[derive(Clone, Debug)]
pub struct CombatSession {
    pub enemy_name: String,
    pub enemy_health: i32,
    pub enemy_max_health: i32,
    pub round: i32,
}

/// Type of game message for styling
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageKind {
    System,
    Room,
    Combat,
    Error,
}

/// A message in the game view
#[derive(Clone, Debug)]
pub struct GameMessage {
    pub kind: MessageKind,
    pub content: String,
}

/// Current game state stored in Bevy resources
#[derive(Resource)]
pub struct GameState {
    // Input state
    pub input_mode: InputMode,
    pub messages: Vec<GameMessage>,

    // Overlay flags
    pub inventory_open: bool,
    pub stats_panel_open: bool,
    pub combat_overlay_open: bool,
    pub command_palette_open: bool,

    // Player state
    pub player_position: IVec2,
    pub player_stats: PlayerStats,

    // Viewport camera
    pub camera_offset: IVec2,

    // Combat state
    pub active_combat: Option<CombatSession>,
    pub combat_action: CombatAction,
    pub combat_target_index: usize,

    // Menu selections
    pub inventory_selection: usize,
    pub inventory_category: InventoryCategory,

    // Current sector/area name
    pub current_sector: String,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            input_mode: InputMode::default(),
            messages: Vec::new(),
            inventory_open: false,
            stats_panel_open: false,
            combat_overlay_open: false,
            command_palette_open: false,
            player_position: IVec2::new(5, 5),
            player_stats: PlayerStats::new(),
            camera_offset: IVec2::ZERO,
            active_combat: None,
            combat_action: CombatAction::default(),
            combat_target_index: 0,
            inventory_selection: 0,
            inventory_category: InventoryCategory::default(),
            current_sector: "Nexus Hub".to_string(),
        }
    }
}

impl GameState {
    /// Add a message to the game view
    pub fn add_message(&mut self, message: GameMessage) {
        self.messages.push(message);
        // Keep only the last 100 messages
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }

    /// Add a system message
    pub fn add_system_message(&mut self, text: &str) {
        self.add_message(GameMessage {
            kind: MessageKind::System,
            content: text.to_string(),
        });
    }

    /// Add a room description message
    pub fn add_room_message(&mut self, text: &str) {
        self.add_message(GameMessage {
            kind: MessageKind::Room,
            content: text.to_string(),
        });
    }

    /// Add a combat message
    pub fn add_combat_message(&mut self, text: &str) {
        self.add_message(GameMessage {
            kind: MessageKind::Combat,
            content: text.to_string(),
        });
    }

    /// Add an error message
    pub fn add_error_message(&mut self, text: &str) {
        self.add_message(GameMessage {
            kind: MessageKind::Error,
            content: text.to_string(),
        });
    }

    /// Check if player is currently in combat
    pub fn is_in_combat(&self) -> bool {
        self.active_combat.is_some()
    }

    /// Check if any overlay is open
    pub fn any_overlay_open(&self) -> bool {
        self.inventory_open
            || self.stats_panel_open
            || self.combat_overlay_open
            || self.command_palette_open
    }

    /// Close all overlays
    pub fn close_all_overlays(&mut self) {
        self.inventory_open = false;
        self.stats_panel_open = false;
        self.combat_overlay_open = false;
        self.command_palette_open = false;
    }
}
