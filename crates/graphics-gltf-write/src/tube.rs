//! The tube: a capped cylinder a meter and a fifth tall, bent by three
//! joints in a row (base, bend at 0.4, tip at 0.8 up), each vertex
//! weighted to the joints around its height so that the tube curves
//! smoothly where one joint hands over to the next.

use std::f32::consts::TAU;

use serde_json::{Value, json};

use crate::Glb;

const SIDES: u16 = 24;
const RINGS: u16 = 25;
const RADIUS: f32 = 0.1;
const HEIGHT: f32 = 1.2;

/// The tube's bytes.
pub fn tube() -> Vec<u8> {
    let mut glb = Glb::default();
    let (mut v, mut indices) = (Mesh::default(), Vec::new());
    for r in 0..RINGS {
        let y = HEIGHT * f32::from(r) / f32::from(RINGS - 1);
        for s in 0..SIDES {
            let (sin, cos) = (TAU * f32::from(s) / f32::from(SIDES)).sin_cos();
            v.push([RADIUS * cos, y, RADIUS * sin], [cos, 0.0, sin]);
        }
    }
    for r in 0..RINGS - 1 {
        for s in 0..SIDES {
            let [a, b] = [s, (s + 1) % SIDES].map(|k| r * SIDES + k);
            indices.extend([a, a + SIDES, b, b, a + SIDES, b + SIDES]);
        }
    }
    cap(&mut v, &mut indices, 0.0);
    cap(&mut v, &mut indices, HEIGHT);
    let primitive = json!({
        "attributes": {
            "POSITION": glb.floats(&v.positions, 3),
            "NORMAL": glb.floats(&v.normals, 3),
            "JOINTS_0": glb.joints(&v.joints),
            "WEIGHTS_0": glb.floats(&v.weights, 4),
        },
        "indices": glb.indices(&indices),
        "material": 0,
    });
    let binds: Vec<f32> = [0.0, -0.4, -0.8]
        .iter()
        .flat_map(|&y| glam::Mat4::from_translation(glam::Vec3::new(0.0, y, 0.0)).to_cols_array())
        .collect();
    let json = json!({
        "asset": {"version": "2.0", "generator": "X_eTaL-graphics graphics-gltf-write"},
        "scene": 0,
        "scenes": [{"nodes": [0, 1]}],
        "nodes": nodes(),
        "meshes": [{"name": "tube", "primitives": [primitive]}],
        "skins": [{"name": "tube", "joints": [1, 2, 3], "inverseBindMatrices": glb.matrices(&binds)}],
        "materials": [{"name": "clay",
            "pbrMetallicRoughness": {"baseColorFactor": [0.8, 0.35, 0.1, 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.45}}],
    });
    glb.finish(json)
}

/// The skinned mesh's node, and the joints: base, bend, tip.
fn nodes() -> Value {
    json!([
        {"name": "tube", "mesh": 0, "skin": 0},
        {"name": "base", "children": [2]},
        {"name": "bend", "translation": [0.0, 0.4, 0.0], "children": [3]},
        {"name": "tip", "translation": [0.0, 0.4, 0.0]},
    ])
}

/// A disk closing the tube at height `y`, facing out of it.
fn cap(v: &mut Mesh, indices: &mut Vec<u16>, y: f32) {
    let up = if y > 0.0 { 1.0 } else { -1.0 };
    let center = v.len();
    v.push([0.0, y, 0.0], [0.0, up, 0.0]);
    for s in 0..SIDES {
        let (sin, cos) = (TAU * f32::from(s) / f32::from(SIDES)).sin_cos();
        v.push([RADIUS * cos, y, RADIUS * sin], [0.0, up, 0.0]);
    }
    for s in 0..SIDES {
        let [a, b] = [s, (s + 1) % SIDES].map(|k| center + 1 + k);
        indices.extend(if up > 0.0 {
            [center, b, a]
        } else {
            [center, a, b]
        });
    }
}

/// The tube's vertices as they are written.
#[derive(Default)]
struct Mesh {
    positions: Vec<f32>,
    normals: Vec<f32>,
    joints: Vec<u16>,
    weights: Vec<f32>,
}

impl Mesh {
    fn len(&self) -> u16 {
        (self.positions.len() / 3) as u16
    }

    /// A vertex, weighted by its height: the base's below the bend, the
    /// bend's to the tip, the tip's above, handed over within 0.1.
    fn push(&mut self, p: [f32; 3], n: [f32; 3]) {
        let step = |at: f32| ((p[1] - at + 0.1) / 0.2).clamp(0.0, 1.0);
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let (to_bend, to_tip) = (smooth(step(0.4)), smooth(step(0.8)));
        self.positions.extend(p);
        self.normals.extend(n);
        self.joints.extend([0, 1, 2, 0]);
        self.weights.extend([
            1.0 - to_bend,
            to_bend * (1.0 - to_tip),
            to_bend * to_tip,
            0.0,
        ]);
    }
}
