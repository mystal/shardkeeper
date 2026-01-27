# Shardkeeper - Game Design Document

A cyberpunk roguelike RPG rendered in a terminal UI.

---

## Setting

You are a **Shardkeeper** - someone who collects and protects data shards in a neon-drenched megacity. The world is controlled by megacorps and rogue AIs. You navigate through dangerous sectors, fight corrupted machines and gang members, and gather shards that contain fragments of a powerful lost AI.

**Starting Location:** Nexus Hub - a relatively safe trading post that serves as your base of operations.

---

## Core Gameplay Loop

1. **Explore** sectors on a tile-based map
2. **Encounter** enemies, NPCs, and terminals
3. **Fight** in turn-based combat or flee
4. **Loot** credits, XP, and items from victories
5. **Talk** to NPCs for quests, info, and trades
6. **Upgrade** your stats and gear
7. **Repeat** - venture into harder sectors

---

## Character Stats

All stats start at **5** and affect different aspects of gameplay:

| Stat | Effect |
|------|--------|
| **BODY** | Melee damage bonus (+0.5 per point), HP pool |
| **REFLEX** | Hit chance (+2% per point), dodge chance (+2% per point), flee chance (+3% per point) |
| **TECH** | Cyberware slots, hacking effectiveness (future) |
| **COOL** | Critical hit chance (+2% per point), crit damage multiplier (+5% per point) |
| **NEURAL** | Cyberkinesis power, energy pool (future) |
| **BIOSCULPT** | Healing efficiency (+10% per point), cyberware tolerance |

**Resources:**
- **Health** (100 base) - reach 0 and you're dead
- **Energy** (50 base) - used for skills and cyberkinesi
- **Credits** - currency for shops
- **Experience** - gain levels, improve stats

---

## Combat System

Combat is **turn-based**. When you encounter hostiles, combat begins.

### Player Actions

| Action | Description |
|--------|-------------|
| **Attack** | Strike the targeted enemy |
| **Flee** | Attempt to escape (chance based on REFLEX vs enemy stars) |
| **Inventory** | Use items mid-combat |
| **Stats** | View your current stats |
| *Skills* | (Disabled - future expansion) |
| *Cyberkinesis* | (Disabled - future expansion) |

### Combat Flow

1. Player selects an action
2. Player action resolves (attack, use item, or flee attempt)
3. Each living enemy takes their turn
4. Repeat until victory, death, or escape

### Damage Formulas

**Player Attack:**
- Base damage = weapon damage + (BODY * 0.5)
- Hit chance = 70 + (REFLEX * 2) - enemy evasion (capped 5-95%)
- Crit chance = 5 + (COOL * 2) (capped 5-30%)
- Crit multiplier = 1.5 + (COOL * 0.05)

**Enemy Attack:**
- Damage = random in enemy's damage range
- Player dodge = 5 + (REFLEX * 2) - (enemy accuracy / 2) (capped 5-50%)
- Berserker enemies deal +50% damage when below 50% HP

**Flee Chance:**
- Base 30 + (REFLEX * 3) - (avg enemy stars * 10) (capped 10-80%)

### Enemies

| Enemy | Stars | HP | Damage | Behavior |
|-------|-------|-----|--------|----------|
| Rogue Drone | ★ | 30 | 4-8 | Aggressive |
| Gang Member | ★★ | 50 | 6-12 | Berserker |
| Security Bot | ★★★ | 75 | 8-16 | Tactical |
| Corrupted AI | ★★★★ | 120 | 12-22 | Tactical |
| Shard Guardian | ★★★★★ | 200 | 18-32 | Tactical (Boss) |

**Behaviors:**
- **Aggressive** - Always attacks
- **Berserker** - Always attacks, +50% damage when wounded
- **Defensive** - Defends (halves incoming damage) when below 30% HP
- **Tactical** - Sometimes defends when wounded

---

## Inventory

Items are categorized into:

- **Weapons** - Equipped for combat damage
- **Cyberware** - Passive bonuses (limited slots based on TECH)
- **Consumables** - Healing items, buffs
- **Junk** - Sell for credits

---

## World Interaction

### Tile Types

| Tile | Symbol | Description |
|------|--------|-------------|
| Floor | . | Passable ground |
| Wall | # | Blocks movement and sight |
| Door | $ | Passable, connects areas |
| Terminal | T | Interactive - access info, hack |
| Void | (empty) | Out of bounds |

### NPCs

NPCs have dialogue trees with multiple response options. Talking to NPCs can:
- Provide information about the world
- Offer quests
- Open shops for trading
- Advance the story

---

## UI Layout

The game uses a terminal-based UI with multiple panels:

```
+------------------+----------+
|                  |  Stats   |
|    Viewport      |  Panel   |
|    (Map View)    |          |
|                  +----------+
|                  | Messages |
+------------------+----------+
|     Hints Bar (controls)    |
+-----------------------------+
```

**Overlays** (modal popups):
- **Inventory** - Browse and use items
- **Stats** - Full stat breakdown
- **Command Palette** - Quick actions
- **Combat** - Combat actions and log (when in combat)

---

## Controls

| Key | Action |
|-----|--------|
| Arrow keys / WASD | Move |
| I | Open inventory |
| S | Open stats |
| P | Command palette |
| Enter | Interact / Confirm |
| Esc | Close overlay / Cancel |
| Tab | Cycle targets (in combat) |
| A/F/etc | Combat action shortcuts |

---

## Progression

- Defeat enemies to earn XP and credits
- Level up to increase stats
- Find better weapons and cyberware
- Unlock new sectors as you collect shards
- Ultimate goal: Reconstruct the lost AI from collected shards

---

## Future Features

- **Skills** - Active abilities with cooldowns
- **Cyberkinesis** - Neural-powered abilities using Energy - might be able to merge with Skills
- **Quest System** - Tracked objectives with rewards
- **Multiple Sectors** - Different areas with unique enemies
- **Permadeath Mode** - True roguelike experience
