//! Pure physics on plain slices. No Bevy types except `DVec2` (a plain f64 2D vector).
//!
//! Why separate from the ECS? These functions are easy to unit-test and easy to reuse
//! with a different integrator later. The systems in `systems.rs` just move data
//! between ECS queries and these functions.
//!
//! YOUR JOB: replace each `todo!()`, then run `cargo test` until everything is green.
//! Suggested order: pairwise_acceleration -> compute_accelerations -> kinetic/potential
//! energy -> leapfrog_step.

#![allow(unused_variables)]

use bevy::math::DVec2;

/// Acceleration felt by a body at `pos_i` due to ONE other body (mass `mass_j` at `pos_j`).
///
/// Concept: Newtonian gravity. The force magnitude is G m_i m_j / r^2, and dividing by m_i
/// gives the acceleration, so a_i does not depend on m_i at all:
///
///     a_i = G * m_j * (pos_j - pos_i) / (|pos_j - pos_i|^2 + eps^2)^(3/2)
///
/// The vector (pos_j - pos_i) gives direction *and* one factor of r; that is why the
/// denominator has a power of 3/2 rather than 1 (the other two powers give 1/r^2).
/// `eps` is the softening length; with eps = 0 this is plain Newton.
///
/// Rust features you need: `DVec2` arithmetic (`a - b`, `v * f64`), `f64::powf` or
/// `f64::sqrt` and `length_squared()`.
pub fn pairwise_acceleration(pos_i: DVec2, pos_j: DVec2, mass_j: f64, g: f64, softening: f64) -> DVec2 {
    todo!("pairwise_acceleration: implement the formula in the doc comment")
}

/// Total acceleration on every body: `out[i] = sum over j != i of pairwise_acceleration(...)`.
///
/// Concept: superposition. Forces add. A body must not attract itself (skip `i == j`).
/// This is O(N^2); that's fine for now and a great thing to optimise in a later milestone.
///
/// Rust features you need: `for i in 0..n` with a nested loop (or `iter().enumerate()`),
/// and writing into `out[i]`. Hint: accumulate into a local `DVec2::ZERO` first.
///
/// `positions`, `masses` and `out` all have the same length.
pub fn compute_accelerations(positions: &[DVec2], masses: &[f64], g: f64, softening: f64, out: &mut [DVec2]) {
    todo!("compute_accelerations: loop over all ordered pairs (i, j), i != j")
}

/// Total kinetic energy: sum of 1/2 m |v|^2.
///
/// Rust features you need: `zip` over two slices, `map`, `sum::<f64>()`.
pub fn kinetic_energy(velocities: &[DVec2], masses: &[f64]) -> f64 {
    todo!("kinetic_energy")
}

/// Total gravitational potential energy: sum over each UNORDERED pair {i, j} of
///
///     U = - G m_i m_j / sqrt(|r_i - r_j|^2 + eps^2)
///
/// Careful: count every pair once, not twice. (Loop `j in (i + 1)..n`.)
pub fn potential_energy(positions: &[DVec2], masses: &[f64], g: f64, softening: f64) -> f64 {
    todo!("potential_energy")
}

/// Total mechanical energy `K + U`. Conserved by real gravity, so how well an integrator
/// conserves it is our main yard-stick. (Already done for you once the two above work.)
pub fn total_energy(positions: &[DVec2], velocities: &[DVec2], masses: &[f64], g: f64, softening: f64) -> f64 {
    kinetic_energy(velocities, masses) + potential_energy(positions, masses, g, softening)
}

/// One step of the leapfrog integrator in "kick-drift-kick" form (a.k.a. velocity Verlet).
///
/// On entry `accelerations` holds a(t) for the current positions. On exit, positions and
/// velocities are advanced by `dt` and `accelerations` holds a(t + dt), ready for the next step.
///
/// Algorithm:
///   1. v <- v + a(t)    * dt/2        (half "kick")
///   2. x <- x + v       * dt          (full "drift", uses the half-kicked v)
///   3. a <- compute_accelerations(x)  (forces at the NEW positions)
///   4. v <- v + a(t+dt) * dt/2        (second half "kick")
///
/// Why bother? Leapfrog is *symplectic* and time-reversible: energy error oscillates
/// instead of growing steadily, so orbits stay closed for very long runs. Plain Euler
/// (x += v dt; v += a dt) would spiral outward. Try it later in the integrator lab!
///
/// Rust features you need: iterating over several slices at once. `for i in 0..n` indexing
/// is perfectly fine; `iter_mut().zip(...)` is the idiomatic upgrade once it works.
/// Remember you can call `compute_accelerations(&positions, masses, g, softening, accelerations)`.
pub fn leapfrog_step(
    positions: &mut [DVec2],
    velocities: &mut [DVec2],
    accelerations: &mut [DVec2],
    masses: &[f64],
    g: f64,
    softening: f64,
    dt: f64,
) {
    todo!("leapfrog_step: kick, drift, recompute accelerations, kick")
}
