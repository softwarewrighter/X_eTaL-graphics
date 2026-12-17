//! A drawable tree from a glTF model: a lit mesh a model mesh drawn by
//! a node (with its surface and texture maps), a skinned mesh a node
//! with a skin (its skinning pass writing what is drawn), and the
//! model's nodes as a node tree with their names.

use graphics_gltf::{Model, ModelMesh};
use graphics_instanced::{Rig, SkinnedMesh};
use graphics_maps::Maps;
use graphics_scenes::{LitMesh, Materials};
use graphics_tree::Tree;

/// The model drawn: a node tree (no joints) over its meshes, its
/// skinned meshes posed by the same values.
pub fn rig_from(
    (device, queue, format): (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
    model: Model,
    materials: &Materials,
) -> Result<Rig, String> {
    let parents: Vec<i64> = model.nodes.iter().map(|n| n.parent).collect();
    let rest: Vec<f64> = model
        .nodes
        .iter()
        .flat_map(|n| n.rest.map(f64::from))
        .collect();
    let names: Vec<&str> = model.nodes.iter().map(|n| n.name.as_str()).collect();
    let tree = Tree::new(&parents, &rest, &[])?.with_names(&names)?;
    // a mesh is uploaded once for the nodes that draw it unskinned
    let rigid = |k: usize| {
        model
            .nodes
            .iter()
            .any(|n| n.mesh == Some(k) && n.skin.is_none())
    };
    let lit = model
        .meshes
        .iter()
        .enumerate()
        .map(|(k, m)| match rigid(k) {
            true => lit_mesh((device, queue, format), m, materials).map(Some),
            false => Ok(None),
        })
        .collect::<Result<Vec<Option<LitMesh>>, String>>()?;
    let slots: Vec<Option<(i64, &LitMesh)>> = model
        .nodes
        .iter()
        .map(|n| match (n.mesh, n.skin) {
            (Some(k), None) => lit[k].as_ref().map(|l| (k as i64, l)),
            _ => None,
        })
        .collect();
    let skinned = skinned_meshes((device, queue, format), &model, materials)?;
    let rig = Rig::new((device, queue, format), tree, &slots, materials);
    rig.with_skins((device, queue, format), (model.skins, skinned), materials)
}

/// A model mesh uploaded, with its surface and maps.
fn lit_mesh(
    (device, queue, format): (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
    m: &ModelMesh,
    materials: &Materials,
) -> Result<LitMesh, String> {
    let maps = match m.maps.is_empty() {
        true => None,
        false => Some(Maps::new((device, queue), m.maps.images())?),
    };
    let geometry = (m.vertices.clone(), m.indices.clone());
    let mut mesh = LitMesh::new((device, format), "gltf", geometry, (materials, maps));
    mesh.surface = m.surface;
    Ok(mesh)
}

/// A skinned mesh a node with a mesh and a skin.
fn skinned_meshes(
    gpu: (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
    model: &Model,
    materials: &Materials,
) -> Result<Vec<SkinnedMesh>, String> {
    let mut out = Vec::new();
    for (k, node) in model.nodes.iter().enumerate() {
        let (Some(mesh), Some(skin)) = (node.mesh, node.skin) else {
            continue;
        };
        let m = &model.meshes[mesh];
        let influences = m.influences.as_deref().unwrap_or_default();
        let joints = model.skins[skin].joints.len();
        let lit = lit_mesh(gpu, m, materials)?;
        let made = SkinnedMesh::new(gpu.0, lit, (&m.vertices, influences), (k, skin, joints))
            .map_err(|e| format!("node {} ({}): {e}", k + 1, node.name))?;
        out.push(made);
    }
    Ok(out)
}
