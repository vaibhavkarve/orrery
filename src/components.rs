//! ECS components. Each one is a small piece of data attached to a body entity.
//!
//! We use `f64` (`DVec2`) for physics: orbits accumulate error over many steps and
//! `f32` would hide the very integrator differences we want to study later.

use bevy::math::DVec2;
use bevy::prelude::*;

/// Marker component: "this entity is a gravitating body".
#[derive(Component, Debug, Default)]
pub struct Body;

#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Position(pub DVec2);

#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Velocity(pub DVec2);

#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Acceleration(pub DVec2);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Mass(pub f64);

/// Global simulation constants (a Bevy `Resource`: one instance for the whole `World`).
#[derive(Resource, Debug, Clone, Copy)]
pub struct GravityConfig {
    /// Gravitational constant. We work in "natural" units, so G = 1 by default.
    pub g: f64,
    /// Plummer softening length, avoids infinite force at tiny separations.
    /// Keep at 0.0 for the milestone-1 tests.
    pub softening: f64,
}

impl Default for GravityConfig {
    fn default() -> Self {
        Self { g: 1.0, softening: 0.0 }
    }
}
