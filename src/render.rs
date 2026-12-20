//! Minimal rendering with Bevy gizmos (immediate-mode shapes; no meshes or assets needed).

use bevy::prelude::*;

use crate::components::*;

pub fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Draw each body as a circle whose radius grows slowly with mass.
pub fn draw_bodies(mut gizmos: Gizmos, bodies: Query<(&Position, &Mass), With<Body>>) {
    for (pos, mass) in &bodies {
        let radius = 3.0 + (mass.0 as f32).cbrt() * 1.5;
        gizmos.circle_2d(pos.0.as_vec2(), radius, Color::srgb(1.0, 0.85, 0.4));
    }
}
