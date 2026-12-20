# Orrery

A gravity simulator built on [Bevy](https://bevyengine.org/)'s ECS, written to **learn** Rust, Bevy and
N-body physics. Long-term goal: a browser (WASM) orbit explorer.

## Status: milestone 1 (core sim) — your turn

The plumbing (app, camera, rendering, scheduling, scenarios, tests) is done. The physics is **yours**:
every `todo!()` below is a stub with a comment explaining the concept, the formula and the Rust/Bevy
features you'll need.

| Order | File | Stub |
|---|---|---|
| 1 | `src/physics.rs` | `pairwise_acceleration` |
| 2 | `src/physics.rs` | `compute_accelerations` |
| 3 | `src/physics.rs` | `kinetic_energy`, `potential_energy` |
| 4 | `src/physics.rs` | `leapfrog_step` |
| 5 | `src/systems.rs` | `gravity_system`, `kick_drift_system`, `kick_system` |

## Setup

Install Rust via [rustup](https://rustup.rs) (Bevy needs a recent stable toolchain; `rustup update` if unsure).
On Linux you also need Bevy's system libraries, see the
[Bevy Linux dependencies](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).
The first build compiles all of Bevy and takes several minutes; later builds are fast.

## Run the tests (they fail until you implement the stubs)

```sh
cargo test --test milestone1 physics_   # pure-math tests, start here
cargo test --test milestone1 ecs_       # the same orbit driven through Bevy systems
cargo test                              # everything
```

A failing test prints `not yet implemented: <what to do>`; that is your next task. Work one test at a time,
e.g. `cargo test --test milestone1 physics_1`.

## Run the app

```sh
cargo run
```

Until the stubs are implemented the app panics at startup with `not yet implemented: ...`. Once they
work you should see a heavy star with a light planet on a circular orbit.

## Layout

- `src/components.rs`: `Position`, `Velocity`, `Acceleration`, `Mass`, `GravityConfig`
- `src/physics.rs`: pure functions on slices, **no Bevy**, easy to test (your first stubs)
- `src/systems.rs`: Bevy systems that apply physics to ECS data (your second set of stubs)
- `src/scenarios.rs`: initial conditions (provided)
- `src/plugin.rs`, `src/render.rs`, `src/main.rs`: plumbing (provided)

## Roadmap

1. Core sim (this milestone)  2. Integrator lab (Euler vs leapfrog vs RK4)  3. Orbit gallery (figure-eight etc.)
4. Stability playground  5. WASM polish. Stretch: massless test particles.
