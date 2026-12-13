//! The rooms' meshes, a part a material: the floor of every open cell,
//! the ceiling of those under the roof and a cap on every wall cell
//! (so the sun's shadows have no gaps), the wall faces that face an
//! open cell, the pillars, braziers and fountain as blocks, and the
//! pool's surface.

use glam::Vec3;

use crate::RoomMap;
use crate::map::WALL_HEIGHT;

/// glTF's metal-roughness: base color (linear), metallic, roughness,
/// alpha (below 1: blended).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub alpha: f32,
}

/// One mesh of one material.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub material: Material,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

const fn material(color: [f32; 3], metallic: f32, roughness: f32, alpha: f32) -> Material {
    Material {
        color,
        metallic,
        roughness,
        alpha,
    }
}

/// The parts in order, and their materials.
const PARTS: [(&str, Material); 8] = [
    ("floor", material([0.4, 0.38, 0.35], 0.0, 0.85, 1.0)),
    ("ceiling", material([0.3, 0.22, 0.16], 0.0, 0.9, 1.0)),
    ("walls", material([0.62, 0.62, 0.66], 0.0, 0.8, 1.0)),
    ("brick", material([0.62, 0.3, 0.22], 0.0, 0.9, 1.0)),
    ("pillars", material([0.95, 0.75, 0.4], 1.0, 0.3, 1.0)),
    ("braziers", material([0.25, 0.25, 0.28], 1.0, 0.5, 1.0)),
    ("fountain", material([0.7, 0.7, 0.72], 0.0, 0.6, 1.0)),
    ("water", material([0.1, 0.3, 0.45], 0.0, 0.08, 0.6)),
];
const SIDES: [Vec3; 4] = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];

/// The face of the box (`center`, `half`) facing `normal` (an axis),
/// two triangles turning counterclockwise seen from outside.
fn face(part: &mut Part, (center, half): (Vec3, Vec3), normal: Vec3) {
    let u = if normal.y == 0.0 { Vec3::Y } else { Vec3::X };
    let v = normal.cross(u);
    let middle = center + normal * half.dot(normal.abs());
    let (hu, hv) = (u * half.dot(u.abs()), v * half.dot(v.abs()));
    let first = part.positions.len() as u32;
    for corner in [-hu - hv, hu - hv, hu + hv, -hu + hv] {
        part.positions.push((middle + corner).to_array());
        part.normals.push(normal.to_array());
    }
    part.indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
}

/// A block standing on the floor of the cell at `at`: its sides, and
/// its top unless it reaches the ceiling.
fn block(part: &mut Part, at: [f32; 3], (half_side, height): (f32, f32)) {
    let half = Vec3::new(half_side, height / 2.0, half_side);
    let center = Vec3::from_array(at) + Vec3::Y * height / 2.0;
    for side in SIDES {
        face(part, (center, half), side);
    }
    if height < WALL_HEIGHT {
        face(part, (center, half), Vec3::Y);
    }
}

/// The rooms of `map`, a part a material (in PARTS' order).
pub fn parts(map: &RoomMap) -> Vec<Part> {
    let mut parts: Vec<Part> = PARTS
        .iter()
        .map(|&(name, material)| Part {
            name,
            material,
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
        })
        .collect();
    let flat = Vec3::new(1.0, 0.0, 1.0);
    for z in 0..map.depth {
        for x in 0..map.width {
            let at = map.center(x, z);
            let ground = Vec3::from_array(at);
            match map.at(x as i64, z as i64) {
                '#' | 'B' => {
                    walls(map, &mut parts, (x, z));
                    // capped, so no light comes down into the wall (unseen
                    // from below; the sun's shadow maps see it)
                    let top = ground + Vec3::Y * WALL_HEIGHT;
                    face(&mut parts[1], (top, flat), Vec3::Y);
                }
                c => {
                    face(&mut parts[0], (ground, flat), Vec3::Y);
                    if !"_~f".contains(c) {
                        face(
                            &mut parts[1],
                            (ground + Vec3::Y * WALL_HEIGHT, flat),
                            Vec3::NEG_Y,
                        );
                    }
                    if "~f".contains(c) {
                        face(&mut parts[7], (ground + Vec3::Y * 0.15, flat), Vec3::Y);
                    }
                    match c {
                        'o' => block(&mut parts[4], at, (0.3, WALL_HEIGHT)),
                        't' => block(&mut parts[5], at, (0.3, 0.7)),
                        'f' => block(&mut parts[6], at, (0.25, 0.6)),
                        _ => {}
                    }
                }
            }
        }
    }
    parts
}

/// The faces of the wall cell at (`x`, `z`) that face open cells.
fn walls(map: &RoomMap, parts: &mut [Part], (x, z): (usize, usize)) {
    let at = map.center(x, z);
    let center = Vec3::new(at[0], WALL_HEIGHT / 2.0, at[2]);
    let half = Vec3::new(1.0, WALL_HEIGHT / 2.0, 1.0);
    let part = if map.at(x as i64, z as i64) == 'B' {
        3
    } else {
        2
    };
    for side in SIDES {
        let (nx, nz) = (x as i64 + side.x as i64, z as i64 + side.z as i64);
        let inside = (0..map.width as i64).contains(&nx) && (0..map.depth as i64).contains(&nz);
        if inside && !"#B".contains(map.at(nx, nz)) {
            face(&mut parts[part], (center, half), side);
        }
    }
}
