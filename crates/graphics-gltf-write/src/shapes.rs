//! The fixture's meshes, materials and nodes.

use serde_json::{Value, json};

use crate::Glb;

/// A face: its normal and the axes its texture's u and up run along
/// (u x up = the normal).
const FACES: [[[f32; 3]; 3]; 6] = [
    [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    [[0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
    [[-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
    [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
    [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
];

/// The cube, half a meter a side from its middle, every map on it and
/// no TANGENT (the loader computes them).
pub fn cube(glb: &mut Glb) -> Value {
    let (mut positions, mut normals, mut uvs, mut indices) = (vec![], vec![], vec![], vec![]);
    for (k, [n, u, up]) in FACES.iter().enumerate() {
        for (s, t) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.extend((0..3).map(|c| 0.5 * (n[c] + s * u[c] + t * up[c])));
            normals.extend(n);
            // u to the right, the image's rows downward (up is v's -)
            uvs.extend([(s + 1.0) / 2.0, (1.0 - t) / 2.0]);
        }
        let base = 4 * k as u16;
        indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
    }
    let attributes = json!({
        "POSITION": glb.floats(&positions, 3),
        "NORMAL": glb.floats(&normals, 3),
        "TEXCOORD_0": glb.floats(&uvs, 2),
    });
    json!({"name": "cube", "primitives": [{"attributes": attributes, "indices": glb.indices(&indices), "material": 0}]})
}

/// A panel 1.2 by 0.8 meters facing +z, with its TANGENT, its normal
/// map at a scale.
pub fn panel(glb: &mut Glb) -> Value {
    let corners = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let positions: Vec<f32> = corners
        .iter()
        .flat_map(|&(s, t)| [0.6 * s, 0.4 * t, 0.0])
        .collect();
    let normals: Vec<f32> = corners.iter().flat_map(|_| [0.0, 0.0, 1.0]).collect();
    let tangents: Vec<f32> = corners.iter().flat_map(|_| [1.0, 0.0, 0.0, 1.0]).collect();
    // three tiles across, two down
    let uvs: Vec<f32> = corners
        .iter()
        .flat_map(|&(s, t)| [(s + 1.0) * 0.75, (1.0 - t) * 0.5])
        .collect();
    let attributes = json!({
        "POSITION": glb.floats(&positions, 3),
        "NORMAL": glb.floats(&normals, 3),
        "TANGENT": glb.floats(&tangents, 4),
        "TEXCOORD_0": glb.floats(&uvs, 2),
    });
    json!({"name": "panel", "primitives": [{"attributes": attributes, "indices": glb.indices(&[0, 1, 2, 0, 2, 3]), "material": 1}]})
}

pub fn materials() -> Value {
    json!([
        {"name": "tiles",
         "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicRoughnessTexture": {"index": 1},
                                  "metallicFactor": 1.0, "roughnessFactor": 1.0},
         "occlusionTexture": {"index": 1, "strength": 1.0},
         "emissiveTexture": {"index": 2}, "emissiveFactor": [1.0, 1.0, 1.0],
         "normalTexture": {"index": 3}},
        {"name": "panel",
         "pbrMetallicRoughness": {"baseColorFactor": [0.35, 0.45, 0.6, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.5},
         "normalTexture": {"index": 3, "scale": 0.6}},
    ])
}

/// The root, the cube turned 35 degrees and tipped 20 toward the eye,
/// and the panel turned 20 degrees toward the middle.
pub fn nodes() -> Value {
    let (half_yaw, half_tip) = (35f32.to_radians() / 2.0, 20f32.to_radians() / 2.0);
    // the yaw (about y) after the tip (about x): q = y * x
    let (sy, cy, sx, cx) = (
        half_yaw.sin(),
        half_yaw.cos(),
        half_tip.sin(),
        half_tip.cos(),
    );
    let cube_turn = [cy * sx, sy * cx, -sy * sx, cy * cx];
    let half = (-20f32).to_radians() / 2.0;
    json!([
        {"name": "textured", "children": [1, 2]},
        {"name": "cube", "mesh": 0, "translation": [-0.7, 0.5, 0.0], "rotation": cube_turn},
        {"name": "panel", "mesh": 1, "translation": [0.75, 0.55, 0.0], "rotation": [0.0, half.sin(), 0.0, half.cos()]},
    ])
}
