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

| Stat | Effect |
|------|--------|
| **BODY** | Melee damage, HP pool |
| **REFLEX** | Hit chance, dodge chance, flee success |
| **TECH** | Cyberware slots, hacking |
| **COOL** | Critical hits, NPC interactions |
| **NEURAL** | Cyberkinesis power, energy pool |
| **BIOSCULPT** | Healing efficiency, cyberware tolerance |

**Resources:**
- **Health** - reach 0 and you're dead
- **Energy** - used for skills and cyberkinesis
- **Credits** - currency for shops
- **Experience** - gain levels, improve stats

---

## Combat System

Combat is **turn-based**. When you encounter hostiles, combat begins.

### Player Actions

- **Attack** - Strike the targeted enemy
- **Flee** - Attempt to escape (harder against stronger enemies)
- **Inventory** - Use items mid-combat
- **Stats** - View your current stats
- *Skills* - (Future)
- *Cyberkinesis* - (Future)

### Combat Flow

1. Player selects an action
2. Player action resolves
3. Each living enemy takes their turn
4. Repeat until victory, death, or escape

### Enemies

Enemies are rated by stars (★ to ★★★★★) indicating difficulty. Higher star enemies have more health, deal more damage, and are harder to flee from.

| Enemy | Stars | Behavior |
|-------|-------|----------|
| Rogue Drone | ★ | Aggressive |
| Gang Member | ★★ | Berserker |
| Security Bot | ★★★ | Tactical |
| Corrupted AI | ★★★★ | Tactical |
| Shard Guardian | ★★★★★ | Tactical (Boss) |

**Behaviors:**
- **Aggressive** - Always attacks
- **Berserker** - Hits harder when wounded
- **Defensive** - Guards when low on health
- **Tactical** - Adapts strategy based on situation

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

| Tile | Description |
|------|-------------|
| Floor | Passable ground |
| Wall | Blocks movement and sight |
| Door | Connects areas |
| Terminal | Interactive - access info, hack |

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
- **Combat** - Combat actions and log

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
