//! A GLB being written: its binary chunk, the views and accessors into
//! it, and the file put together from a JSON document; and a GLB's JSON
//! changed, for files made wrong on purpose.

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
    pub fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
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
    pub fn floats(&mut self, data: &[f32], width: usize) -> usize {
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
    pub fn indices(&mut self, data: &[u16]) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|i| i.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34963));
        self.accessors.push(
            json!({"bufferView": view, "componentType": 5123, "count": data.len(), "type": "SCALAR"}),
        );
        self.accessors.len() - 1
    }

    /// Joints four a vertex (JOINTS_0: unsigned shorts, VEC4).
    pub fn joints(&mut self, data: &[u16]) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|i| i.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34962));
        self.accessors
            .push(json!({"bufferView": view, "componentType": 5123,
            "count": data.len() / 4, "type": "VEC4"}));
        self.accessors.len() - 1
    }

    /// 4 by 4 matrices, column by column (MAT4), as inverse bind
    /// matrices are given.
    pub fn matrices(&mut self, data: &[f32]) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|f| f.to_le_bytes()).collect();
        let view = self.view(&bytes, None);
        self.accessors
            .push(json!({"bufferView": view, "componentType": 5126,
            "count": data.len() / 16, "type": "MAT4"}));
        self.accessors.len() - 1
    }

    /// The GLB: `json` (with this buffer's views and accessors) and the
    /// binary chunk.
    pub fn finish(mut self, mut json: Value) -> Vec<u8> {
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

/// The GLB `bytes` with its JSON chunk changed by `edit`, the binary
/// chunk kept: a fixture made wrong on purpose.
pub fn edited(bytes: &[u8], edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let length = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let mut json: Value = serde_json::from_slice(&bytes[20..20 + length]).unwrap_or_default();
    edit(&mut json);
    let mut text = serde_json::to_vec(&json).unwrap_or_default();
    while !text.len().is_multiple_of(4) {
        text.push(b' ');
    }
    let rest = &bytes[20 + length..];
    let mut out = Vec::new();
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(((20 + text.len() + rest.len()) as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend(rest);
    out
}
