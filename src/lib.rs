//! Orrery: an N-body gravity simulator built on Bevy's ECS.
//!
//! Layout (read in this order):
//! - [`components`]: the data (Position, Velocity, Mass, Acceleration).
//! - [`physics`]:    pure math on slices. NO Bevy. **Your first stubs live here.**
//! - [`systems`]:    thin Bevy systems that call into `physics`. **Your ECS stubs live here.**
//! - [`scenarios`]:  ready-made initial conditions (provided).
//! - [`render`]:     drawing bodies on screen (provided plumbing).
//! - [`plugin`]:     wires everything into a Bevy `Plugin` (provided plumbing).

pub mod components;
pub mod physics;
pub mod plugin;
pub mod render;
pub mod scenarios;
pub mod systems;

pub use plugin::OrreryPlugin;
