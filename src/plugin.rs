//! Wiring: spawn bodies, schedule systems. Provided plumbing; you shouldn't need to edit this
//! until you add new features (e.g. a different integrator in milestone 2).

use bevy::math::DVec2;
use bevy::prelude::*;

use crate::components::*;
use crate::render::{draw_bodies, setup_camera};
use crate::scenarios::{Scenario, two_body_circular};
use crate::systems::*;

pub struct OrreryPlugin;

impl Plugin for OrreryPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GravityConfig::default())
            // 120 physics steps per second regardless of frame rate.
            .insert_resource(Time::<Fixed>::from_hz(120.0))
            .add_systems(Startup, (setup_camera, spawn_default_scenario, gravity_system).chain())
            .add_systems(
                FixedUpdate,
                (kick_drift_system, gravity_system, kick_system).chain(),
            )
            .add_systems(Update, draw_bodies);
    }
}

/// Spawn one entity per body described by `scenario`.
pub fn spawn_scenario(commands: &mut Commands, scenario: &Scenario) {
    for ((p, v), m) in scenario.positions.iter().zip(&scenario.velocities).zip(&scenario.masses) {
        commands.spawn((Body, Position(*p), Velocity(*v), Mass(*m), Acceleration(DVec2::ZERO)));
    }
}

fn spawn_default_scenario(mut commands: Commands, config: Res<GravityConfig>) {
    // A heavy "star" and a light "planet" on a circular orbit. Distances are in "world units"
    // that the renderer draws 1:1 as pixels.
    spawn_scenario(&mut commands, &two_body_circular(1000.0, 1.0, 200.0, config.g));
}
