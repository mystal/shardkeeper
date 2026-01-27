//! Combat mechanics and calculations
//!
//! Damage formulas based on player stats:
//! - BODY: Melee damage, HP pool
//! - REFLEX: Dodge/hit chance, initiative
//! - TECH: Cyberware slots, hacking (future)
//! - COOL: Critical chance, NPC influence
//! - NEURAL: Cyberkinesis power, Energy pool (future)
//! - BIOSCULPT: Healing efficiency, cyberware tolerance

use crate::state::PlayerStats;
use super::enemy::Enemy;

/// Calculate base player attack damage
/// Formula: base_weapon_damage + (BODY * 0.5)
pub fn calculate_player_base_damage(stats: &PlayerStats, weapon_damage: (i32, i32)) -> i32 {
    let base = rand_range(weapon_damage.0, weapon_damage.1);
    let body_bonus = (stats.body as f64 * 0.5) as i32;
    base + body_bonus
}

/// Calculate player hit chance against an enemy
/// Formula: 70 + (REFLEX * 2) - enemy_evasion, capped at 5-95
pub fn calculate_hit_chance(stats: &PlayerStats, enemy: &Enemy) -> i32 {
    let base = 70;
    let reflex_bonus = stats.reflex * 2;
    let chance = base + reflex_bonus - enemy.evasion;
    chance.clamp(5, 95)
}

/// Calculate player dodge chance against an enemy
/// Formula: 5 + (REFLEX * 2) - enemy_accuracy/2, capped at 5-50
pub fn calculate_dodge_chance(stats: &PlayerStats, enemy: &Enemy) -> i32 {
    let base = 5;
    let reflex_bonus = stats.reflex * 2;
    let accuracy_penalty = enemy.accuracy / 2;
    let chance = base + reflex_bonus - accuracy_penalty;
    chance.clamp(5, 50)
}

/// Calculate critical hit chance
/// Formula: 5 + (COOL * 2), capped at 5-30
pub fn calculate_crit_chance(stats: &PlayerStats) -> i32 {
    let base = 5;
    let cool_bonus = stats.cool * 2;
    (base + cool_bonus).clamp(5, 30)
}

/// Calculate critical damage multiplier
/// Formula: 1.5 + (COOL * 0.05)
pub fn calculate_crit_multiplier(stats: &PlayerStats) -> f64 {
    1.5 + (stats.cool as f64 * 0.05)
}

/// Calculate flee chance
/// Formula: 30 + (REFLEX * 3) - (average_enemy_stars * 10), capped at 10-80
pub fn calculate_flee_chance(stats: &PlayerStats, enemies: &[Enemy]) -> i32 {
    let base = 30;
    let reflex_bonus = stats.reflex * 3;

    let total_stars: i32 = enemies.iter().map(|e| e.stars as i32).sum();
    let enemy_count = enemies.len().max(1) as i32;
    let avg_stars = total_stars / enemy_count;
    let star_penalty = avg_stars * 10;

    let chance = base + reflex_bonus - star_penalty;
    chance.clamp(10, 80)
}

/// Calculate total damage dealt by player
/// Includes critical hit calculation
pub fn calculate_damage(
    stats: &PlayerStats,
    weapon_damage: (i32, i32),
    enemy: &Enemy,
) -> DamageResult {
    // Check for hit
    let hit_chance = calculate_hit_chance(stats, enemy);
    if !roll_chance(hit_chance) {
        return DamageResult {
            damage: 0,
            hit: false,
            critical: false,
        };
    }

    // Calculate base damage
    let base_damage = calculate_player_base_damage(stats, weapon_damage);

    // Check for critical
    let crit_chance = calculate_crit_chance(stats);
    let is_crit = roll_chance(crit_chance);

    let final_damage = if is_crit {
        let multiplier = calculate_crit_multiplier(stats);
        (base_damage as f64 * multiplier) as i32
    } else {
        base_damage
    };

    DamageResult {
        damage: final_damage,
        hit: true,
        critical: is_crit,
    }
}

/// Calculate enemy damage against player
pub fn calculate_enemy_damage(enemy: &Enemy, stats: &PlayerStats) -> EnemyDamageResult {
    // Check if player dodges
    let dodge_chance = calculate_dodge_chance(stats, enemy);
    if roll_chance(dodge_chance) {
        return EnemyDamageResult {
            damage: 0,
            hit: false,
        };
    }

    // Check if enemy hits (their accuracy vs base miss chance)
    let hit_roll = rand_range(1, 100);
    if hit_roll > enemy.accuracy {
        return EnemyDamageResult {
            damage: 0,
            hit: false,
        };
    }

    // Calculate damage
    let damage = enemy.calculate_attack_damage();

    EnemyDamageResult {
        damage,
        hit: true,
    }
}

/// Calculate healing from consumables
/// Formula: base_heal * (1 + BIOSCULPT * 0.1)
pub fn calculate_healing(stats: &PlayerStats, base_heal: i32) -> i32 {
    let multiplier = 1.0 + (stats.biosculpt as f64 * 0.1);
    (base_heal as f64 * multiplier) as i32
}

/// Result of a player attack
#[derive(Clone, Debug)]
pub struct DamageResult {
    pub damage: i32,
    pub hit: bool,
    pub critical: bool,
}

/// Result of an enemy attack
#[derive(Clone, Debug)]
pub struct EnemyDamageResult {
    pub damage: i32,
    pub hit: bool,
}

// RNG helpers
fn rand_range(min: i32, max: i32) -> i32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    min + ((seed as i32).abs() % (max - min + 1))
}

fn roll_chance(percent: i32) -> bool {
    rand_range(1, 100) <= percent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_stats() -> PlayerStats {
        PlayerStats::new()
    }

    #[test]
    fn test_hit_chance_calculation() {
        let stats = default_stats();
        let enemy = Enemy::from_name("Rogue Drone").unwrap();

        let chance = calculate_hit_chance(&stats, &enemy);
        // 70 + (5 * 2) - 10 = 70
        assert_eq!(chance, 70);
    }

    #[test]
    fn test_crit_chance_calculation() {
        let stats = default_stats();
        let chance = calculate_crit_chance(&stats);
        // 5 + (5 * 2) = 15
        assert_eq!(chance, 15);
    }

    #[test]
    fn test_flee_chance_calculation() {
        let stats = default_stats();
        let enemies = vec![Enemy::from_name("Rogue Drone").unwrap()];

        let chance = calculate_flee_chance(&stats, &enemies);
        // 30 + (5 * 3) - (1 * 10) = 35
        assert_eq!(chance, 35);
    }
}
