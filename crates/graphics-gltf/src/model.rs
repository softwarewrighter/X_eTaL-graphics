//! A model read from a GLB: checked as a whole, then its meshes and
//! nodes read.

use std::path::Path;

use graphics_math::{Indices, Surface, Vertex};
use graphics_skin::{Influence, Skin};

use crate::Maps;

/// A mesh: one or more primitives as one list of triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Indices,
    /// Its material: emissive (times its strength) as glow, metallic,
    /// roughness, and alpha by its alpha mode.
    pub surface: Surface,
    /// Its material's texture maps.
    pub maps: Maps,
    /// Its vertices' joints and weights (JOINTS_0, WEIGHTS_0), if any.
    pub influences: Option<Vec<Influence>>,
}

/// A node: its name (empty if none), its parent (from 1, 0 for none),
/// its mesh (an index into the meshes), its skin (an index into the
/// skins: the mesh is drawn where the skin's joints take it, not at the
/// node), and its rest transform as a row (x y z, a quaternion, three
/// scales, white).
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub name: String,
    pub parent: i64,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
    pub rest: [f32; 13],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub meshes: Vec<ModelMesh>,
    /// The default scene's nodes, every parent before its children.
    pub nodes: Vec<Node>,
    /// Its skins, their joints counted as the nodes are.
    pub skins: Vec<Skin>,
}

/// The model in the GLB at `path`; errors name the path.
pub fn load(path: &Path) -> Result<Model, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The model in GLB `bytes`.
pub fn parse(bytes: &[u8]) -> Result<Model, String> {
    let gltf = gltf::Gltf::from_slice(bytes).map_err(|e| match e {
        gltf::Error::Validation(v) => unsupported(&v),
        e => format!("not a glTF 2.0 binary (GLB) file ({e})"),
    })?;
    check(&gltf.document)?;
    let blob = gltf.blob.as_deref().unwrap_or_default();
    let images = graphics_gltf_maps::decode(&gltf.document, blob)?;
    let meshes = gltf
        .document
        .meshes()
        .map(|m| crate::mesh::read(&m, blob, &images))
        .collect::<Result<Vec<_>, String>>()?;
    let (nodes, places) = crate::nodes::read(&gltf.document)?;
    let skins = crate::skins::read(&gltf.document, blob, &places)?;
    let model = Model {
        meshes,
        nodes,
        skins,
    };
    crate::skins::check(&model)?;
    Ok(model)
}

/// What the file uses that is not supported yet, by name.
fn check(doc: &gltf::Document) -> Result<(), String> {
    let version = &doc.as_json().asset.version;
    if version != "2.0" {
        return Err(format!("glTF {version}: only glTF 2.0 is read"));
    }
    match doc
        .buffers()
        .any(|b| !matches!(b.source(), gltf::buffer::Source::Bin))
    {
        true => Err("buffers outside the GLB's own are not supported (use a .glb)".into()),
        false => Ok(()),
    }
}

/// A validation failure: a required extension named, else the errors.
fn unsupported(errors: &[(gltf::json::Path, gltf::json::validation::Error)]) -> String {
    let text: Vec<String> = errors.iter().map(|(p, e)| format!("{p}: {e}")).collect();
    format!("not a glTF 2.0 file this reads: {}", text.join("; "))
}
