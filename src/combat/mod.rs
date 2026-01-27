//! Combat system module
//!
//! Turn-based combat with:
//! - Enemy stats and behaviors
//! - Damage calculations based on player stats
//! - Combat flow management
//! - Rewards (XP, credits, items)

mod enemy;
mod combat_state;
mod mechanics;

pub use enemy::{Enemy, EnemyBehavior, EnemyTemplate, ENEMY_TEMPLATES};
pub use combat_state::{CombatState, CombatEnemy, CombatLogEntry, CombatLogKind, CombatResult};
pub use mechanics::{calculate_damage, calculate_hit_chance, calculate_flee_chance};
