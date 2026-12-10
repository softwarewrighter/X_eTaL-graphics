//! The rooms as a GLB: a mesh, a material and a node a part, positions
//! and normals and 32-bit indices in one binary buffer. The same map
//! makes the same bytes.

use serde_json::{Value, json};

use crate::{Part, RoomMap, parts};

/// glTF's codes: float and unsigned int components, vertex and index
/// buffer targets.
const FLOAT: u32 = 5126;
const UINT: u32 = 5125;
const VERTICES: u32 = 34962;
const INDICES: u32 = 34963;

/// The GLB of `map`'s rooms.
pub fn rooms_glb(map: &RoomMap) -> Vec<u8> {
    let parts = parts(map);
    let (bin, views, accessors, meshes) = buffers(&parts);
    let doc = json!({
        "asset": {"version": "2.0", "generator": "X_eTaL-graphics graphics-rooms"},
        "scene": 0,
        "scenes": [{"nodes": (0..parts.len()).collect::<Vec<_>>()}],
        "nodes": parts.iter().enumerate().map(|(k, p)| json!({"name": p.name, "mesh": k})).collect::<Vec<_>>(),
        "meshes": meshes,
        "materials": parts.iter().map(material).collect::<Vec<_>>(),
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [{"byteLength": bin.len()}],
    });
    container(doc.to_string().into_bytes(), bin)
}

/// The binary buffer of `parts` (positions, normals and indices, a
/// part after another), its views and accessors, and a mesh a part.
fn buffers(parts: &[Part]) -> (Vec<u8>, Vec<Value>, Vec<Value>, Vec<Value>) {
    let mut bin: Vec<u8> = Vec::new();
    let (mut views, mut accessors) = (Vec::new(), Vec::new());
    let mut add = |bytes: &[u8], target: u32, accessor: Value| {
        views.push(json!({"buffer": 0, "byteOffset": bin.len(), "byteLength": bytes.len(), "target": target}));
        bin.extend_from_slice(bytes);
        let mut a = accessor;
        a["bufferView"] = json!(views.len() - 1);
        accessors.push(a);
        accessors.len() - 1
    };
    let mut meshes = Vec::new();
    for p in parts {
        let (lo, hi) = bounds(p);
        let floats = |v: &[[f32; 3]]| {
            v.iter()
                .flatten()
                .flat_map(|f| f.to_le_bytes())
                .collect::<Vec<u8>>()
        };
        let n = p.positions.len();
        let position = add(
            &floats(&p.positions),
            VERTICES,
            json!({"componentType": FLOAT, "count": n, "type": "VEC3", "min": lo, "max": hi}),
        );
        let normal = add(
            &floats(&p.normals),
            VERTICES,
            json!({"componentType": FLOAT, "count": n, "type": "VEC3"}),
        );
        let indices: Vec<u8> = p.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
        let index = add(
            &indices,
            INDICES,
            json!({"componentType": UINT, "count": p.indices.len(), "type": "SCALAR"}),
        );
        meshes.push(json!({"name": p.name, "primitives": [{
            "attributes": {"POSITION": position, "NORMAL": normal},
            "indices": index,
            "material": meshes.len(),
        }]}));
    }
    (bin, views, accessors, meshes)
}

/// The smallest and largest x y z of `p`'s positions.
fn bounds(p: &Part) -> ([f32; 3], [f32; 3]) {
    p.positions
        .iter()
        .fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| {
            (
                [0, 1, 2].map(|i| lo[i].min(q[i])),
                [0, 1, 2].map(|i| hi[i].max(q[i])),
            )
        })
}

fn material(p: &Part) -> Value {
    let m = p.material;
    let [r, g, b] = m.color;
    let mut v = json!({"name": p.name, "pbrMetallicRoughness": {
        "baseColorFactor": [r, g, b, m.alpha],
        "metallicFactor": m.metallic,
        "roughnessFactor": m.roughness,
    }});
    if m.alpha < 1.0 {
        v["alphaMode"] = json!("BLEND");
    }
    v
}

/// The GLB container: the header, the JSON chunk (padded with spaces)
/// and the binary chunk (padded with zeros), each to 4 bytes.
fn container(mut json: Vec<u8>, mut bin: Vec<u8>) -> Vec<u8> {
    json.resize(json.len().next_multiple_of(4), b' ');
    bin.resize(bin.len().next_multiple_of(4), 0);
    let total = 12 + 8 + json.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total);
    for word in [0x4654_6C67, 2, total as u32, json.len() as u32, 0x4E4F_534A] {
        out.extend_from_slice(&u32::to_le_bytes(word));
    }
    out.extend_from_slice(&json);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E_4942u32.to_le_bytes());
    out.extend_from_slice(&bin);
    out
}
