//! Dialogue system module
//!
//! NPC dialogue trees with:
//! - Dialogue nodes with text and responses
//! - Response selection
//! - Quest/shop triggers from dialogue

mod dialogue_data;

pub use dialogue_data::{DialogueNode, DialogueResponse, DialogueTree, NPC_DIALOGUES};
