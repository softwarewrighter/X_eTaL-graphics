//! The textured fixture's writer (tests/fixtures/textured): a GLB made
//! here, every byte from this code, so it is free to use and easy to
//! change. A cube with every map (base color, metal-roughness with
//! occlusion packed in one image, a JPEG emissive ring, bumps in a
//! normal map) and no tangents; a panel with tangents and the normal
//! map alone, at a scale.

mod art;
mod shapes;

use serde_json::{Value, json};

/// A GLB being written: its binary chunk and the JSON's views and
/// accessors into it.
#[derive(Default)]
pub struct Glb {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Glb {
    /// `bytes` as a buffer view (4-byte aligned); its index.
    fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let mut view =
            json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len()});
        if let Some(t) = target {
            view["target"] = json!(t);
        }
        self.bin.extend(bytes);
        self.views.push(view);
        self.views.len() - 1
    }

    /// Floats `width` at a time (VEC2, VEC3, VEC4) as an accessor.
    fn floats(&mut self, data: &[f32], width: usize) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|f| f.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34962));
        let count = data.len() / width;
        let mut accessor = json!({"bufferView": view, "componentType": 5126, "count": count,
            "type": format!("VEC{width}")});
        if width == 3 {
            let bound = |pick: fn(f32, f32) -> f32, from: f32| {
                (0..3)
                    .map(|c| {
                        data.iter()
                            .skip(c)
                            .step_by(3)
                            .fold(from, |a, &b| pick(a, b))
                    })
                    .collect::<Vec<_>>()
            };
            accessor["min"] = json!(bound(f32::min, f32::MAX));
            accessor["max"] = json!(bound(f32::max, f32::MIN));
        }
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }

    /// Triangle indices as an accessor.
    fn indices(&mut self, data: &[u16]) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|i| i.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34963));
        self.accessors.push(
            json!({"bufferView": view, "componentType": 5123, "count": data.len(), "type": "SCALAR"}),
        );
        self.accessors.len() - 1
    }

    /// The GLB: `json` (with this buffer's views and accessors) and the
    /// binary chunk.
    fn finish(mut self, mut json: Value) -> Vec<u8> {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        json["buffers"] = json!([{"byteLength": self.bin.len()}]);
        json["bufferViews"] = json!(self.views);
        json["accessors"] = json!(self.accessors);
        let mut text = serde_json::to_vec(&json).unwrap_or_default();
        while !text.len().is_multiple_of(4) {
            text.push(b' ');
        }
        let total = 12 + 8 + text.len() + 8 + self.bin.len();
        let mut out = Vec::new();
        out.extend(b"glTF");
        out.extend(2u32.to_le_bytes());
        out.extend((total as u32).to_le_bytes());
        out.extend((text.len() as u32).to_le_bytes());
        out.extend(b"JSON");
        out.extend(text);
        out.extend((self.bin.len() as u32).to_le_bytes());
        out.extend(b"BIN\0");
        out.extend(self.bin);
        out
    }
}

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
