//! Enemy definitions and templates
//!
//! Enemy types from the GDD:
//! - Rogue Drone (★) - Aggressive
//! - Gang Member (★★) - Aggressive/Berserker
//! - Security Bot (★★★) - Tactical
//! - Corrupted AI (★★★★) - Tactical/Defensive
//! - Shard Guardian (★★★★★) - Tactical

use serde::{Deserialize, Serialize};

/// Enemy behavior patterns that determine AI actions
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnemyBehavior {
    /// Always attacks, no special logic
    Aggressive,
    /// Guards/defends when health is low
    Defensive,
    /// Deals more damage when wounded
    Berserker,
    /// Uses abilities, targets weakest (or in this case, uses better targeting)
    Tactical,
}

impl EnemyBehavior {
    pub fn label(&self) -> &'static str {
        match self {
            EnemyBehavior::Aggressive => "Aggressive",
            EnemyBehavior::Defensive => "Defensive",
            EnemyBehavior::Berserker => "Berserker",
            EnemyBehavior::Tactical => "Tactical",
        }
    }
}

/// Template for creating enemies - defines base stats
#[derive(Clone, Debug)]
pub struct EnemyTemplate {
    /// Display name
    pub name: &'static str,
    /// Star rating (difficulty 1-5)
    pub stars: u8,
    /// Base health
    pub base_health: i32,
    /// Base damage (min)
    pub damage_min: i32,
    /// Base damage (max)
    pub damage_max: i32,
    /// Hit chance (0-100)
    pub accuracy: i32,
    /// Dodge chance (0-100)
    pub evasion: i32,
    /// Primary behavior
    pub behavior: EnemyBehavior,
    /// XP reward on kill
    pub xp_reward: i64,
    /// Credits reward (min)
    pub credits_min: i64,
    /// Credits reward (max)
    pub credits_max: i64,
    /// Possible item drops (item_id, drop_chance 0-100)
    pub drops: &'static [(u32, u8)],
}

/// Enemy templates from the GDD
pub static ENEMY_TEMPLATES: &[EnemyTemplate] = &[
    // ★ Rogue Drone - Basic enemy, aggressive
    EnemyTemplate {
        name: "Rogue Drone",
        stars: 1,
        base_health: 30,
        damage_min: 4,
        damage_max: 8,
        accuracy: 65,
        evasion: 10,
        behavior: EnemyBehavior::Aggressive,
        xp_reward: 15,
        credits_min: 5,
        credits_max: 15,
        drops: &[(1, 30), (2, 10)], // Junk chip, small stim
    },
    // ★★ Gang Member - Tougher, can go berserker
    EnemyTemplate {
        name: "Gang Member",
        stars: 2,
        base_health: 50,
        damage_min: 6,
        damage_max: 12,
        accuracy: 70,
        evasion: 15,
        behavior: EnemyBehavior::Berserker,
        xp_reward: 35,
        credits_min: 15,
        credits_max: 35,
        drops: &[(3, 40), (4, 20)], // Stim pack, basic weapon
    },
    // ★★★ Security Bot - Defensive, accurate
    EnemyTemplate {
        name: "Security Bot",
        stars: 3,
        base_health: 75,
        damage_min: 8,
        damage_max: 16,
        accuracy: 80,
        evasion: 5,
        behavior: EnemyBehavior::Tactical,
        xp_reward: 60,
        credits_min: 30,
        credits_max: 60,
        drops: &[(5, 35), (6, 15)], // Tech component, armor piece
    },
    // ★★★★ Corrupted AI - Very dangerous
    EnemyTemplate {
        name: "Corrupted AI",
        stars: 4,
        base_health: 120,
        damage_min: 12,
        damage_max: 22,
        accuracy: 85,
        evasion: 20,
        behavior: EnemyBehavior::Tactical,
        xp_reward: 120,
        credits_min: 75,
        credits_max: 150,
        drops: &[(7, 50), (8, 25)], // Shard fragment, rare cyberware
    },
    // ★★★★★ Shard Guardian - Boss-tier
    EnemyTemplate {
        name: "Shard Guardian",
        stars: 5,
        base_health: 200,
        damage_min: 18,
        damage_max: 32,
        accuracy: 90,
        evasion: 25,
        behavior: EnemyBehavior::Tactical,
        xp_reward: 300,
        credits_min: 200,
        credits_max: 400,
        drops: &[(9, 100), (10, 50)], // Major shard (guaranteed), unique item
    },
];

/// Runtime enemy instance
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enemy {
    /// Template name (for lookup)
    pub template_name: String,
    /// Current health
    pub health: i32,
    /// Maximum health
    pub max_health: i32,
    /// Damage range (min, max)
    pub damage: (i32, i32),
    /// Hit chance (0-100)
    pub accuracy: i32,
    /// Dodge chance (0-100)
    pub evasion: i32,
    /// AI behavior
    pub behavior: EnemyBehavior,
    /// Star rating
    pub stars: u8,
    /// XP on defeat
    pub xp_reward: i64,
    /// Credit range on defeat
    pub credits_reward: (i64, i64),
    /// Is currently defending (halves incoming damage)
    pub is_defending: bool,
    /// Status effects (for future expansion)
    pub status_effects: Vec<String>,
}

impl Enemy {
    /// Create an enemy from a template
    pub fn from_template(template: &EnemyTemplate) -> Self {
        Self {
            template_name: template.name.to_string(),
            health: template.base_health,
            max_health: template.base_health,
            damage: (template.damage_min, template.damage_max),
            accuracy: template.accuracy,
            evasion: template.evasion,
            behavior: template.behavior,
            stars: template.stars,
            xp_reward: template.xp_reward,
            credits_reward: (template.credits_min, template.credits_max),
            is_defending: false,
            status_effects: Vec::new(),
        }
    }

    /// Create an enemy by template name
    pub fn from_name(name: &str) -> Option<Self> {
        ENEMY_TEMPLATES
            .iter()
            .find(|t| t.name == name)
            .map(Self::from_template)
    }

    /// Get display name
    pub fn name(&self) -> &str {
        &self.template_name
    }

    /// Get star rating as string
    pub fn stars_display(&self) -> String {
        "★".repeat(self.stars as usize)
    }

    /// Check if enemy is alive
    pub fn is_alive(&self) -> bool {
        self.health > 0
    }

    /// Get health percentage
    pub fn health_percent(&self) -> f64 {
        self.health as f64 / self.max_health as f64
    }

    /// Get status string based on health
    pub fn status_text(&self) -> &'static str {
        let percent = self.health_percent();
        if percent >= 0.8 {
            "Healthy"
        } else if percent >= 0.5 {
            "Wounded"
        } else if percent >= 0.25 {
            "Bloodied"
        } else {
            "Critical"
        }
    }

    /// Apply damage to this enemy, returns actual damage dealt
    pub fn take_damage(&mut self, damage: i32) -> i32 {
        let actual_damage = if self.is_defending {
            damage / 2 // Defending halves damage
        } else {
            damage
        };

        let actual = actual_damage.min(self.health);
        self.health = (self.health - actual).max(0);
        self.is_defending = false; // Defending ends after taking a hit
        actual
    }

    /// Decide what action to take based on behavior
    pub fn decide_action(&self) -> EnemyAction {
        match self.behavior {
            EnemyBehavior::Aggressive => EnemyAction::Attack,
            EnemyBehavior::Defensive => {
                if self.health_percent() < 0.3 {
                    EnemyAction::Defend
                } else {
                    EnemyAction::Attack
                }
            }
            EnemyBehavior::Berserker => EnemyAction::Attack, // Always attack, bonus damage when wounded
            EnemyBehavior::Tactical => {
                // Tactical enemies sometimes defend when wounded
                if self.health_percent() < 0.4 && rand_chance(30) {
                    EnemyAction::Defend
                } else {
                    EnemyAction::Attack
                }
            }
        }
    }

    /// Calculate damage output, accounting for berserker rage
    pub fn calculate_attack_damage(&self) -> i32 {
        let base_damage = rand_range(self.damage.0, self.damage.1);

        // Berserker bonus: +50% damage when below 50% health
        if self.behavior == EnemyBehavior::Berserker && self.health_percent() < 0.5 {
            (base_damage as f64 * 1.5) as i32
        } else {
            base_damage
        }
    }
}

/// Actions an enemy can take
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyAction {
    Attack,
    Defend,
}

// Simple RNG helpers (we'll use these for combat calculations)
fn rand_range(min: i32, max: i32) -> i32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    min + ((seed as i32).abs() % (max - min + 1))
}

fn rand_chance(percent: i32) -> bool {
    rand_range(1, 100) <= percent
}
