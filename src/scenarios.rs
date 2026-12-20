//! Initial conditions (provided, not a stub). Pure functions, no Bevy ECS needed.

use bevy::math::DVec2;

/// Initial state of a set of bodies.
#[derive(Debug, Clone)]
pub struct Scenario {
    pub positions: Vec<DVec2>,
    pub velocities: Vec<DVec2>,
    pub masses: Vec<f64>,
}

/// Two bodies on exact circular orbits about their common centre of mass,
/// which sits at the origin and is at rest.
///
/// Derivation: the relative orbit is a circular orbit of radius `r` about total mass
/// `M = m1 + m2`, so relative speed is `sqrt(G M / r)`; each body gets a share
/// proportional to the *other* body's mass.
pub fn two_body_circular(m1: f64, m2: f64, r: f64, g: f64) -> Scenario {
    let m = m1 + m2;
    let v_rel = (g * m / r).sqrt();
    Scenario {
        positions: vec![DVec2::new(-r * m2 / m, 0.0), DVec2::new(r * m1 / m, 0.0)],
        velocities: vec![DVec2::new(0.0, -v_rel * m2 / m), DVec2::new(0.0, v_rel * m1 / m)],
        masses: vec![m1, m2],
    }
}

/// Orbital period of the two-body circular orbit above (Kepler's third law).
pub fn two_body_period(m1: f64, m2: f64, r: f64, g: f64) -> f64 {
    2.0 * std::f64::consts::PI * (r.powi(3) / (g * (m1 + m2))).sqrt()
}
