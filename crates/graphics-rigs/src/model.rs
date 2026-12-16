//! A drawable tree from a glTF model: a lit mesh a model mesh (with its
//! surface and texture maps), and the model's nodes as a node tree with
//! their names.

use graphics_gltf::Model;
use graphics_instanced::Rig;
use graphics_maps::Maps;
use graphics_scenes::{LitMesh, Materials};
use graphics_tree::Tree;

/// The model drawn: a node tree (no joints) over its meshes.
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
    let lit = model
        .meshes
        .into_iter()
        .map(|m| {
            let maps = match m.maps.is_empty() {
                true => None,
                false => Some(Maps::new((device, queue), m.maps.images())?),
            };
            let geometry = (m.vertices, m.indices);
            let mut mesh = LitMesh::new((device, format), "gltf", geometry, (materials, maps));
            mesh.surface = m.surface;
            Ok(mesh)
        })
        .collect::<Result<Vec<LitMesh>, String>>()?;
    let slots: Vec<Option<(i64, &LitMesh)>> = model
        .nodes
        .iter()
        .map(|n| n.mesh.map(|k| (k as i64, &lit[k])))
        .collect();
    Ok(Rig::new((device, queue, format), tree, &slots, materials))
}
