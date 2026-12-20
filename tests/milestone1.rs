//! Milestone 1 acceptance tests. They FAIL until you implement the stubs
//! (they panic with `not yet implemented: ...` pointing at what to do next).
//!
//! Run just the physics ones first:  cargo test --test milestone1 physics_
//! Then the ECS one:                  cargo test --test milestone1 ecs_

use bevy::math::DVec2;
use bevy::prelude::*;
use orrery::components::*;
use orrery::physics::*;
use orrery::scenarios::*;
use orrery::systems::*;

const G: f64 = 1.0;

fn approx(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn physics_1_pairwise_points_toward_other_body_with_inverse_square_law() {
    // Body j sits 2 units to the right with mass 8: |a| = G*8/2^2 = 2, pointing +x.
    let a = pairwise_acceleration(DVec2::ZERO, DVec2::new(2.0, 0.0), 8.0, G, 0.0);
    assert!(approx(a.x, 2.0, 1e-12) && approx(a.y, 0.0, 1e-12), "got {a:?}");
    // Doubling the distance quarters the acceleration.
    let b = pairwise_acceleration(DVec2::ZERO, DVec2::new(0.0, -4.0), 8.0, G, 0.0);
    assert!(approx(b.y, -0.5, 1e-12) && approx(b.x, 0.0, 1e-12), "got {b:?}");
}

#[test]
fn physics_2_accelerations_obey_newtons_third_law() {
    let pos = [DVec2::new(0.0, 0.0), DVec2::new(3.0, 4.0), DVec2::new(-2.0, 1.0)];
    let m = [5.0, 2.0, 3.0];
    let mut a = [DVec2::ZERO; 3];
    compute_accelerations(&pos, &m, G, 0.0, &mut a);
    // Total momentum change must vanish: sum m_i a_i = 0.
    let net: DVec2 = a.iter().zip(&m).map(|(a, m)| *a * *m).sum();
    assert!(net.length() < 1e-12, "net force {net:?}");
    // Each body is pulled toward the others, so body 1 (far right/up) accelerates back toward the origin side.
    assert!(a[1].x < 0.0 && a[1].y < 0.0, "a1 = {:?}", a[1]);
}

#[test]
fn physics_3_energy_of_circular_orbit_is_minus_half_gm1m2_over_r() {
    // For a circular orbit E = -G m1 m2 / (2 r).
    let (m1, m2, r) = (3.0, 1.0, 2.0);
    let s = two_body_circular(m1, m2, r, G);
    let e = total_energy(&s.positions, &s.velocities, &s.masses, G, 0.0);
    assert!(approx(e, -G * m1 * m2 / (2.0 * r), 1e-12), "E = {e}");
}

fn run_orbit(steps_per_period: usize, periods: usize) -> (Scenario, Vec<DVec2>, f64, f64) {
    let (m1, m2, r) = (1.0, 0.5, 1.0);
    let mut s = two_body_circular(m1, m2, r, G);
    let period = two_body_period(m1, m2, r, G);
    let dt = period / steps_per_period as f64;
    let e0 = total_energy(&s.positions, &s.velocities, &s.masses, G, 0.0);
    let start = s.positions.clone();
    let mut acc = vec![DVec2::ZERO; 2];
    compute_accelerations(&s.positions, &s.masses, G, 0.0, &mut acc);
    let mut max_drift: f64 = 0.0;
    for _ in 0..steps_per_period * periods {
        leapfrog_step(&mut s.positions, &mut s.velocities, &mut acc, &s.masses, G, 0.0, dt);
        let e = total_energy(&s.positions, &s.velocities, &s.masses, G, 0.0);
        max_drift = max_drift.max(((e - e0) / e0).abs());
    }
    (s, start, e0, max_drift)
}

#[test]
fn physics_4_leapfrog_returns_to_start_after_one_period() {
    let (s, start, _, _) = run_orbit(1000, 1);
    for (p, p0) in s.positions.iter().zip(&start) {
        assert!((*p - *p0).length() < 1e-4, "ended at {p:?}, started at {p0:?}");
    }
}

#[test]
fn physics_5_leapfrog_energy_drift_stays_small_over_many_orbits() {
    let (_, _, _, max_drift) = run_orbit(500, 20);
    assert!(max_drift < 1e-4, "max relative energy drift {max_drift:e}");
}

#[test]
fn physics_6_leapfrog_conserves_total_momentum() {
    let mut s = two_body_circular(2.0, 1.0, 1.0, G);
    let mut acc = vec![DVec2::ZERO; 2];
    compute_accelerations(&s.positions, &s.masses, G, 0.0, &mut acc);
    for _ in 0..100 {
        leapfrog_step(&mut s.positions, &mut s.velocities, &mut acc, &s.masses, G, 0.0, 0.01);
    }
    let p: DVec2 = s.velocities.iter().zip(&s.masses).map(|(v, m)| *v * *m).sum();
    assert!(p.length() < 1e-12, "momentum {p:?}");
}

/// Same orbit, but driven through the real Bevy schedule you will run in the app.
#[test]
fn ecs_leapfrog_systems_keep_energy_and_close_the_orbit() {
    let (m1, m2, r) = (1.0, 0.5, 1.0);
    let config = GravityConfig { g: G, softening: 0.0 };
    let period = two_body_period(m1, m2, r, G);
    let steps = 1000;
    let dt = period / steps as f64;

    let mut world = World::new();
    world.insert_resource(config);
    let mut fixed = Time::<Fixed>::default();
    fixed.set_timestep(std::time::Duration::from_secs_f64(dt));
    // `Time<Fixed>` only reports a delta while "expended into"; mimic what Bevy does each tick:
    fixed.advance_by(std::time::Duration::from_secs_f64(dt));
    world.insert_resource(fixed);

    let s = two_body_circular(m1, m2, r, G);
    for ((p, v), m) in s.positions.iter().zip(&s.velocities).zip(&s.masses) {
        world.spawn((Body, Position(*p), Velocity(*v), Mass(*m), Acceleration::default()));
    }

    let mut startup = Schedule::default();
    startup.add_systems(gravity_system);
    startup.run(&mut world);

    let mut step = Schedule::default();
    step.add_systems((kick_drift_system, gravity_system, kick_system).chain());

    let e0 = world_energy(&mut world, config);
    for _ in 0..steps {
        step.run(&mut world);
    }
    let e1 = world_energy(&mut world, config);
    assert!(((e1 - e0) / e0).abs() < 1e-4, "energy {e0} -> {e1}");

    let mut q = world.query::<&Position>();
    let ends: Vec<DVec2> = q.iter(&world).map(|p| p.0).collect();
    for (end, start) in ends.iter().zip(&s.positions) {
        assert!((*end - *start).length() < 1e-3, "ended at {end:?}, started at {start:?}");
    }
}
