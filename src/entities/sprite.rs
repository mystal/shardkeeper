//! Sprite definitions for world entities

use bevy::prelude::*;
use ratatui::style::Color;

/// A visual representation of an entity in the viewport
#[derive(Clone, Debug)]
pub struct Sprite {
    /// Character glyph to display
    pub glyph: char,
    /// Foreground color
    pub fg: Color,
    /// Optional background color
    pub bg: Option<Color>,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            glyph: '?',
            fg: Color::White,
            bg: None,
        }
    }
}

impl Sprite {
    pub fn new(glyph: char, fg: Color) -> Self {
        Self { glyph, fg, bg: None }
    }

    pub fn with_bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }
}

/// Type of world entity
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKind {
    Npc,
    Enemy,
    Item,
    Interactable,
}

/// A world entity that can be rendered in the viewport
#[derive(Clone, Debug)]
pub struct WorldEntity {
    /// Unique identifier
    pub id: u32,
    /// Entity type
    pub kind: EntityKind,
    /// Display name
    pub name: String,
    /// Position in world coordinates
    pub position: IVec2,
    /// Visual sprite
    pub sprite: Sprite,
    /// Whether the entity blocks movement
    pub blocking: bool,
    /// Whether the entity is currently visible
    pub visible: bool,
}

impl WorldEntity {
    pub fn new(id: u32, kind: EntityKind, name: impl Into<String>, position: IVec2, sprite: Sprite) -> Self {
        Self {
            id,
            kind,
            name: name.into(),
            position,
            sprite,
            blocking: matches!(kind, EntityKind::Npc | EntityKind::Enemy),
            visible: true,
        }
    }

    /// Create an NPC entity
    pub fn npc(id: u32, name: impl Into<String>, position: IVec2) -> Self {
        Self::new(
            id,
            EntityKind::Npc,
            name,
            position,
            Sprite::new('☺', Color::Rgb(255, 220, 100)),  // U+263A smiley face
        )
    }

    /// Create an enemy entity
    pub fn enemy(id: u32, name: impl Into<String>, position: IVec2) -> Self {
        Self::new(
            id,
            EntityKind::Enemy,
            name,
            position,
            Sprite::new('☠', Color::Rgb(255, 80, 80)),  // U+2620 skull
        )
    }

    /// Create an item entity
    pub fn item(id: u32, name: impl Into<String>, position: IVec2) -> Self {
        Self::new(
            id,
            EntityKind::Item,
            name,
            position,
            Sprite::new('◆', Color::Rgb(100, 255, 150)),  // U+25C6 black diamond
        )
    }

    /// Create an interactable entity (terminal, door, etc.)
    pub fn interactable(id: u32, name: impl Into<String>, position: IVec2, glyph: char) -> Self {
        Self::new(
            id,
            EntityKind::Interactable,
            name,
            position,
            Sprite::new(glyph, Color::Rgb(0, 255, 180)),
        )
    }
}

/// Resource containing all world entities
#[derive(Resource, Default)]
pub struct WorldEntities {
    entities: Vec<WorldEntity>,
    next_id: u32,
}

impl WorldEntities {
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            next_id: 1,
        }
    }

    /// Spawn a new entity and return its ID
    pub fn spawn(&mut self, mut entity: WorldEntity) -> u32 {
        let id = self.next_id;
        entity.id = id;
        self.next_id += 1;
        self.entities.push(entity);
        id
    }

    /// Get all entities
    pub fn iter(&self) -> impl Iterator<Item = &WorldEntity> {
        self.entities.iter()
    }

    /// Get mutable reference to all entities
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut WorldEntity> {
        self.entities.iter_mut()
    }

    /// Get entity by ID
    pub fn get(&self, id: u32) -> Option<&WorldEntity> {
        self.entities.iter().find(|e| e.id == id)
    }

    /// Get mutable entity by ID
    pub fn get_mut(&mut self, id: u32) -> Option<&mut WorldEntity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    /// Get entity at position
    pub fn at_position(&self, pos: IVec2) -> Option<&WorldEntity> {
        self.entities.iter().find(|e| e.position == pos && e.visible)
    }

    /// Remove entity by ID
    pub fn despawn(&mut self, id: u32) {
        self.entities.retain(|e| e.id != id);
    }

    /// Check if position is blocked by an entity
    pub fn is_blocked(&self, pos: IVec2) -> bool {
        self.entities.iter().any(|e| e.position == pos && e.blocking && e.visible)
    }

    /// Get all visible entities within a rect
    pub fn in_rect(&self, min: IVec2, max: IVec2) -> impl Iterator<Item = &WorldEntity> {
        self.entities.iter().filter(move |e| {
            e.visible
                && e.position.x >= min.x
                && e.position.x <= max.x
                && e.position.y >= min.y
                && e.position.y <= max.y
        })
    }

    /// Create demo entities for testing
    pub fn demo() -> Self {
        let mut world = Self::new();

        // Add some NPCs
        world.spawn(WorldEntity::npc(0, "Data Broker", IVec2::new(12, 8)));
        world.spawn(WorldEntity::npc(0, "Fixer", IVec2::new(28, 11)));

        // Add some enemies
        world.spawn(WorldEntity::enemy(0, "Rogue Drone", IVec2::new(30, 12)));
        world.spawn(WorldEntity::enemy(0, "Gang Member", IVec2::new(32, 10)));

        // Add some items
        world.spawn(WorldEntity::item(0, "Stim Pack", IVec2::new(6, 3)));
        world.spawn(WorldEntity::item(0, "Credit Chip", IVec2::new(18, 7)));

        world
    }
}
