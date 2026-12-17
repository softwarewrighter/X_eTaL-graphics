//! The textured fixture (tests/fixtures/textured): a cube with every map
//! (base color, metal-roughness with occlusion packed in one image, a
//! JPEG emissive ring, bumps in a normal map) and no tangents; a panel
//! with tangents and the normal map alone, at a scale.

use serde_json::{Value, json};

use crate::{Glb, art, shapes};

/// The textured fixture's bytes.
pub fn textured() -> Vec<u8> {
    let mut glb = Glb::default();
    let images: Vec<Value> = art::images()
        .into_iter()
        .map(|(bytes, mime)| json!({"bufferView": glb.view(&bytes, None), "mimeType": mime}))
        .collect();
    let meshes = json!([shapes::cube(&mut glb), shapes::panel(&mut glb)]);
    let json = json!({
        "asset": {"version": "2.0", "generator": "X_eTaL-graphics tests/write"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": shapes::nodes(),
        "meshes": meshes,
        "materials": shapes::materials(),
        "textures": (0..4).map(|k| json!({"source": k, "sampler": 0})).collect::<Vec<_>>(),
        "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}],
        "images": images,
    });
    glb.finish(json)
}
