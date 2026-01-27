//! Combat state management
//!
//! Tracks active combat session, turn order, and combat log.

use serde::{Deserialize, Serialize};
use super::enemy::Enemy;

/// A combat log entry for display
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CombatLogEntry {
    /// Round number
    pub round: i32,
    /// Message text
    pub message: String,
    /// Entry type for coloring
    pub kind: CombatLogKind,
}

/// Type of combat log entry
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatLogKind {
    /// Player action (cyan)
    PlayerAction,
    /// Enemy action (red)
    EnemyAction,
    /// System message (green) - combat start, victory, etc.
    System,
    /// Critical hit or special event (gold)
    Special,
}

/// An enemy participating in combat
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CombatEnemy {
    /// The enemy data
    pub enemy: Enemy,
    /// Is this enemy currently targeted by the player
    pub is_targeted: bool,
}

impl CombatEnemy {
    pub fn new(enemy: Enemy) -> Self {
        Self {
            enemy,
            is_targeted: false,
        }
    }
}

/// Result of a completed combat
#[derive(Clone, Debug, Default)]
pub struct CombatResult {
    /// Did the player win?
    pub victory: bool,
    /// Total XP earned
    pub xp_earned: i64,
    /// Total credits earned
    pub credits_earned: i64,
    /// Items dropped (item IDs)
    pub items_dropped: Vec<u32>,
}

/// Active combat session state
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CombatState {
    /// Current round number
    pub round: i32,
    /// Enemies in this combat
    pub enemies: Vec<CombatEnemy>,
    /// Index of currently targeted enemy
    pub target_index: usize,
    /// Combat log (most recent entries)
    pub log: Vec<CombatLogEntry>,
    /// Has the player acted this round?
    pub player_acted: bool,
    /// Is combat over?
    pub is_over: bool,
    /// Did player flee?
    pub player_fled: bool,
}

impl Default for CombatState {
    fn default() -> Self {
        Self {
            round: 1,
            enemies: Vec::new(),
            target_index: 0,
            log: Vec::new(),
            player_acted: false,
            is_over: false,
            player_fled: false,
        }
    }
}

impl CombatState {
    /// Start a new combat with the given enemies
    pub fn new(enemies: Vec<Enemy>) -> Self {
        let mut combat_enemies: Vec<CombatEnemy> = enemies
            .into_iter()
            .map(CombatEnemy::new)
            .collect();

        // Target the first enemy by default
        if !combat_enemies.is_empty() {
            combat_enemies[0].is_targeted = true;
        }

        let mut state = Self {
            round: 1,
            enemies: combat_enemies,
            target_index: 0,
            log: Vec::new(),
            player_acted: false,
            is_over: false,
            player_fled: false,
        };

        state.add_log(CombatLogKind::System, "Combat initiated!".to_string());
        state
    }

    /// Add a log entry
    pub fn add_log(&mut self, kind: CombatLogKind, message: String) {
        self.log.push(CombatLogEntry {
            round: self.round,
            message,
            kind,
        });

        // Keep only last 50 entries
        if self.log.len() > 50 {
            self.log.remove(0);
        }
    }

    /// Get the currently targeted enemy
    pub fn current_target(&self) -> Option<&CombatEnemy> {
        self.enemies.get(self.target_index)
    }

    /// Get mutable reference to currently targeted enemy
    pub fn current_target_mut(&mut self) -> Option<&mut CombatEnemy> {
        self.enemies.get_mut(self.target_index)
    }

    /// Switch to next valid target
    pub fn next_target(&mut self) {
        if self.enemies.is_empty() {
            return;
        }

        // Clear current target
        if let Some(enemy) = self.enemies.get_mut(self.target_index) {
            enemy.is_targeted = false;
        }

        // Find next alive enemy
        let start = self.target_index;
        loop {
            self.target_index = (self.target_index + 1) % self.enemies.len();
            if self.enemies[self.target_index].enemy.is_alive() {
                break;
            }
            // If we've gone full circle without finding anyone, stop
            if self.target_index == start {
                break;
            }
        }

        // Set new target
        if let Some(enemy) = self.enemies.get_mut(self.target_index) {
            enemy.is_targeted = true;
        }
    }

    /// Switch to previous valid target
    pub fn previous_target(&mut self) {
        if self.enemies.is_empty() {
            return;
        }

        // Clear current target
        if let Some(enemy) = self.enemies.get_mut(self.target_index) {
            enemy.is_targeted = false;
        }

        // Find previous alive enemy
        let start = self.target_index;
        loop {
            if self.target_index == 0 {
                self.target_index = self.enemies.len() - 1;
            } else {
                self.target_index -= 1;
            }
            if self.enemies[self.target_index].enemy.is_alive() {
                break;
            }
            if self.target_index == start {
                break;
            }
        }

        // Set new target
        if let Some(enemy) = self.enemies.get_mut(self.target_index) {
            enemy.is_targeted = true;
        }
    }

    /// Check if all enemies are dead
    pub fn all_enemies_dead(&self) -> bool {
        self.enemies.iter().all(|e| !e.enemy.is_alive())
    }

    /// Get all living enemies
    pub fn living_enemies(&self) -> impl Iterator<Item = &CombatEnemy> {
        self.enemies.iter().filter(|e| e.enemy.is_alive())
    }

    /// Get mutable living enemies
    pub fn living_enemies_mut(&mut self) -> impl Iterator<Item = &mut CombatEnemy> {
        self.enemies.iter_mut().filter(|e| e.enemy.is_alive())
    }

    /// Advance to next round
    pub fn next_round(&mut self) {
        self.round += 1;
        self.player_acted = false;
    }

    /// Calculate total rewards from defeated enemies
    pub fn calculate_rewards(&self) -> CombatResult {
        let mut result = CombatResult {
            victory: self.all_enemies_dead(),
            ..Default::default()
        };

        for combat_enemy in &self.enemies {
            if !combat_enemy.enemy.is_alive() {
                result.xp_earned += combat_enemy.enemy.xp_reward;
                // Random credits within range
                let (min, max) = combat_enemy.enemy.credits_reward;
                result.credits_earned += rand_range(min, max);
            }
        }

        result
    }

    /// Get combat log entries for display (most recent first)
    pub fn get_log_display(&self, max_entries: usize) -> Vec<&CombatLogEntry> {
        self.log.iter().rev().take(max_entries).collect()
    }
}

fn rand_range(min: i64, max: i64) -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    min + ((seed as i64).abs() % (max - min + 1))
}
