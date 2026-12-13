//! The six faces about a point light: +x, -x, +y, -y, +z, -z, each a
//! quarter-turn perspective view out from the light to its radius.

use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3};

/// The nearest a face sees (meters from the light).
const NEAR: f32 = 0.05;

/// The face matrices of a light at `at` reaching `radius`, in face order.
pub fn faces(at: Vec3, radius: f32) -> [Mat4; 6] {
    let proj = perspective(90f32.to_radians(), 1.0, NEAR, radius.max(NEAR * 2.0));
    let looks = [
        (Vec3::X, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
        (Vec3::Y, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::Z),
        (Vec3::Z, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y),
    ];
    looks.map(|(dir, up)| proj * look_at_mat4(at, at + dir, up))
}

/// Which face sees the direction `d` from the light: its largest axis.
pub fn face_of(d: Vec3) -> usize {
    let a = d.abs();
    if a.x >= a.y && a.x >= a.z {
        usize::from(d.x < 0.0)
    } else if a.y >= a.z {
        2 + usize::from(d.y < 0.0)
    } else {
        4 + usize::from(d.z < 0.0)
    }
}
