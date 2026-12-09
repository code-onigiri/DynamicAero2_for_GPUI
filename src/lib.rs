//! DynamicAero2 theme data and GPUI palette helpers.
//!
//! The crate supplies DynamicAero2 palettes and control visuals. Applications supply state and editing behavior.

pub mod controls;
pub mod text_input;
mod theme;

pub use theme::{Palette, ThemeKind, color_resource};
