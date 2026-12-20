//! Bevy systems: the ECS side of the simulation.
//!
//! A *system* is an ordinary function whose arguments tell Bevy what data it needs:
//! `Query<...>` to read/write components, `Res<...>` for resources. Bevy inspects the
//! signature and runs systems (in parallel when they don't conflict).
//!
//! Two ways to build these (pick one, you can try the other later!):
//!   (a) Per-entity: iterate a `Query` and do the math directly on components.
//!   (b) Bridge: copy components into `Vec`s, call the pure functions in `physics.rs`,
//!       copy the results back. Less "ECS-y", but reuses and tests the physics code.
//!
//! The Gravity system is naturally an ALL-PAIRS problem, so a plain query loop needs
//! something like `query.iter_combinations()` (read-only pairs) or a snapshot of positions.
//!
//! Scheduling (set up for you in plugin.rs):
//!   Startup:     gravity_system                       (so a(0) exists)
//!   FixedUpdate: kick_drift_system -> gravity_system -> kick_system   (chained, in order)
//! This is the same 4-step leapfrog as in `physics::leapfrog_step`, but split across systems.

#![allow(unused_variables, unused_mut)]

use bevy::prelude::*;

use crate::components::*;

/// Recompute `Acceleration` on every `Body` from the current `Position`s and `Mass`es.
///
/// Concept: this is `physics::compute_accelerations`, expressed over ECS data.
/// Bevy features: `Query<(&Position, &Mass, &mut Acceleration), With<Body>>`,
/// `Res<GravityConfig>`, `Query::iter()` / `iter_mut()` / `iter_combinations()`.
/// Note the borrow checker: you cannot hold `&Position` iteration and `&mut Acceleration`
/// iteration of the same query at once. A common trick is to collect a snapshot first.
pub fn gravity_system(
    config: Res<GravityConfig>,
    mut bodies: Query<(&Position, &Mass, &mut Acceleration), With<Body>>,
) {
    todo!("gravity_system: fill in Acceleration for every body")
}

/// Leapfrog steps 1 and 2: half-kick the velocity with the current acceleration,
/// then drift the position with the new velocity.  v += a * dt/2;  x += v * dt.
///
/// `Res<Time<Fixed>>` is the fixed-timestep clock; `time.delta_secs_f64()` is dt.
pub fn kick_drift_system(
    time: Res<Time<Fixed>>,
    mut bodies: Query<(&mut Position, &mut Velocity, &Acceleration), With<Body>>,
) {
    todo!("kick_drift_system: half-kick velocity, then drift position")
}

/// Leapfrog step 4: second half-kick with the NEW acceleration.  v += a * dt/2.
pub fn kick_system(
    time: Res<Time<Fixed>>,
    mut bodies: Query<(&mut Velocity, &Acceleration), With<Body>>,
) {
    todo!("kick_system: second half-kick")
}

/// Handy for tests/diagnostics: total energy of all bodies in the world.
/// (Provided as an exercise-free helper once `physics::total_energy` works.)
pub fn world_energy(world: &mut World, config: GravityConfig) -> f64 {
    let mut q = world.query_filtered::<(&Position, &Velocity, &Mass), With<Body>>();
    let (mut p, mut v, mut m) = (vec![], vec![], vec![]);
    for (pos, vel, mass) in q.iter(world) {
        p.push(pos.0);
        v.push(vel.0);
        m.push(mass.0);
    }
    crate::physics::total_energy(&p, &v, &m, config.g, config.softening)
}
