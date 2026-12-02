//! Meshes as vertex and index arrays.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// A vertex with position, normal and color.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

/// The six faces: outward normal and color.
pub(crate) const FACES: [(Vec3, [f32; 3]); 6] = [
    (Vec3::X, [0.90, 0.30, 0.25]),
    (Vec3::NEG_X, [0.25, 0.75, 0.80]),
    (Vec3::Y, [0.35, 0.80, 0.35]),
    (Vec3::NEG_Y, [0.80, 0.35, 0.75]),
    (Vec3::Z, [0.30, 0.45, 0.90]),
    (Vec3::NEG_Z, [0.90, 0.80, 0.30]),
];

/// A unit cube centered on the origin: four vertices per face so each
/// face has its own normal and color; triangles counterclockwise seen
/// from outside.
pub fn cube_mesh() -> (Vec<Vertex>, Vec<u16>) {
    let mut mesh = (Vec::with_capacity(24), Vec::with_capacity(36));
    for (normal, color) in FACES {
        push_face(&mut mesh, (Vec3::ZERO, Vec3::splat(0.5)), normal, color);
    }
    mesh
}

/// One face of the box (`center`, `half` extents) whose outward normal
/// is `normal` (an axis): four vertices, two counterclockwise triangles.
pub(crate) fn push_face(
    (vertices, indices): &mut (Vec<Vertex>, Vec<u16>),
    (center, half): (Vec3, Vec3),
    normal: Vec3,
    color: [f32; 3],
) {
    let up = if normal.y.abs() > 0.5 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let side = up.cross(normal);
    let base = vertices.len() as u16;
    for (s, u) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = center + (normal + side * s + up * u) * half;
        vertices.push(Vertex {
            position: p.to_array(),
            normal: normal.to_array(),
            color,
        });
    }
    indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
}
