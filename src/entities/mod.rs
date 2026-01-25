//! Game entities (player, NPCs, items)
//!
//! This module contains:
//! - Sprite definitions for visual representation
//! - World entities (NPCs, enemies, items)
//! - Entity management resource

mod sprite;

pub use sprite::{EntityKind, Sprite, WorldEntities, WorldEntity};
