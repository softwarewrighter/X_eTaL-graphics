//! Directions and their places on a map (longitude across, from the
//! top down), and the sky as lib/sky.wgsl draws it, without the sun
//! (the sun lights things itself).

use glam::Vec3;
use std::f32::consts::PI;

/// Where `d` (a unit direction) falls on a map: across and down, 0 to 1
/// (lib/shade.wgsl's env_place).
pub fn place(d: Vec3) -> [f32; 2] {
    let across = d.x.atan2(-d.z) / (2.0 * PI) + 0.5;
    let down = d.y.clamp(-1.0, 1.0).acos() / PI;
    [across, down]
}

/// The direction at `[across, down]` on a map.
pub fn direction([across, down]: [f32; 2]) -> Vec3 {
    let around = (across - 0.5) * 2.0 * PI;
    let from_top = down * PI;
    let level = from_top.sin();
    Vec3::new(level * around.sin(), from_top.cos(), -level * around.cos())
}

/// The sky's color toward `d`: the zenith's overhead fading to the
/// horizon's and down to the ground's (`colors`: zenith, horizon,
/// ground, linear).
pub fn sky(colors: &[[f32; 3]; 3], d: Vec3) -> [f32; 3] {
    let [zenith, horizon, ground] = colors.map(Vec3::from_array);
    let color = if d.y >= 0.0 {
        horizon.lerp(zenith, d.y.sqrt())
    } else {
        horizon.lerp(ground, (-d.y).sqrt())
    };
    color.to_array()
}
