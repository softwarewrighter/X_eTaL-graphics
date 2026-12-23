//! try-3D-modelling-engines' goblin skinned: every part moved to where it stands at
//! rest and weighted wholly to its own node, every node a joint bound
//! where it stands at rest. Posed by the rows that pose the rigid goblin,
//! it is drawn as that goblin is.

use glam::{Mat3, Mat4, Vec3};
use serde_json::{Value, json};

use crate::Glb;

/// The goblin in `rigid` (try-3D-modelling-engines' goblin_rig.glb) made skinned.
pub fn goblin(rigid: &[u8]) -> Result<Vec<u8>, String> {
    let gltf = gltf::Gltf::from_slice(rigid).map_err(|e| e.to_string())?;
    let blob = gltf.blob.as_deref().ok_or("no binary chunk")?;
    let mut json: Value =
        serde_json::to_value(gltf.document.as_json()).map_err(|e| e.to_string())?;
    let world = worlds(&gltf.document);
    let mut glb = Glb::default();
    let mut meshes = Vec::new();
    for node in gltf.document.nodes() {
        let Some(mesh) = node.mesh() else { continue };
        let k = node.index();
        let primitives = mesh
            .primitives()
            .map(|p| part(&mut glb, &p, blob, (k, world[k])))
            .collect::<Result<Vec<Value>, String>>()?;
        json["nodes"][k]["mesh"] = json!(meshes.len());
        json["nodes"][k]["skin"] = json!(0);
        meshes.push(json!({"name": node.name().unwrap_or(""), "primitives": primitives}));
    }
    let binds: Vec<f32> = world
        .iter()
        .flat_map(|w| w.inverse().to_cols_array())
        .collect();
    let joints: Vec<usize> = (0..world.len()).collect();
    json["meshes"] = json!(meshes);
    json["skins"] =
        json!([{"name": "goblin", "joints": joints, "inverseBindMatrices": glb.matrices(&binds)}]);
    json["asset"]["generator"] =
        json!("X_eTaL-graphics graphics-gltf-write, from try-sculta's goblin_rig");
    Ok(glb.finish(json))
}

/// Every node's world transform at rest, by its glTF index.
fn worlds(doc: &gltf::Document) -> Vec<Mat4> {
    let mut world = vec![Mat4::IDENTITY; doc.nodes().len()];
    let mut stack: Vec<(gltf::Node, Mat4)> = doc
        .default_scene()
        .into_iter()
        .flat_map(|s| s.nodes())
        .map(|n| (n, Mat4::IDENTITY))
        .collect();
    while let Some((node, parent)) = stack.pop() {
        let w = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        world[node.index()] = w;
        stack.extend(node.children().map(|c| (c, w)));
    }
    world
}

/// A primitive of node `k`'s mesh moved by the node's `world` transform
/// and weighted wholly to joint `k`.
fn part(
    glb: &mut Glb,
    p: &gltf::Primitive,
    blob: &[u8],
    (k, world): (usize, Mat4),
) -> Result<Value, String> {
    let reader = p.reader(|_| Some(blob));
    let normal = Mat3::from_mat4(world).inverse().transpose();
    let positions: Vec<f32> = reader
        .read_positions()
        .ok_or("no POSITION")?
        .flat_map(|q| world.transform_point3(Vec3::from(q)).to_array())
        .collect();
    let normals: Vec<f32> = reader
        .read_normals()
        .ok_or("no NORMAL")?
        .flat_map(|n| (normal * Vec3::from(n)).normalize().to_array())
        .collect();
    let count = positions.len() / 3;
    let joint = u16::try_from(k).map_err(|_| "too many nodes")?;
    let indices = reader
        .read_indices()
        .ok_or("no indices")?
        .into_u32()
        .map(|i| u16::try_from(i).map_err(|_| "over 65,536 vertices".to_string()))
        .collect::<Result<Vec<u16>, String>>()?;
    Ok(json!({
        "attributes": {
            "POSITION": glb.floats(&positions, 3),
            "NORMAL": glb.floats(&normals, 3),
            "JOINTS_0": glb.joints(&[joint, 0, 0, 0].repeat(count)),
            "WEIGHTS_0": glb.floats(&[1.0, 0.0, 0.0, 0.0].repeat(count), 4),
        },
        "indices": glb.indices(&indices),
        "material": p.material().index(),
    }))
}
