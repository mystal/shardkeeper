//! UI rendering and layout
//!
//! This module contains:
//! - Color constants and styles (cyberpunk theme)
//! - Layout definitions
//! - Overlay widgets

pub mod constants;
pub mod layout;
pub mod overlays;

pub use constants::{UiColors, UiStyles};
pub use layout::{compute_layout, render_main_layout};
