//! glTF 2.0 binaries (GLB) read into what the renderer draws (try-3D-modelling-engines'
//! asks T3 and T4): its meshes, each once however many nodes draw it,
//! with base color, metal-roughness and emissive from their materials
//! and their textures as maps (base color, metal-roughness, emissive,
//! normal, occlusion: the GLB's PNG and JPEG images, through TEXCOORD_0;
//! TANGENT read, or computed for a normal map), and their joints and
//! weights (JOINTS_0, WEIGHTS_0); its nodes, parents first, each with
//! its name, parent, mesh, skin and rest transform, ready to make a node
//! tree; and its skins, their joints counted as the nodes are, with
//! their inverse bind matrices. Samplers are the renderer's (repeating,
//! filtered as it draws); animations are not read. What is not
//! supported yet (more than four joints a vertex, morph targets,
//! required extensions, lines and points, a second set of texture
//! coordinates, images outside the GLB, a base color map with alpha) is
//! an error naming it. No GPU: everything is unit-tested.

mod mesh;
mod model;
mod nodes;
mod skins;
mod tangents;

pub use graphics_gltf_maps::Maps;
pub use model::{Model, ModelMesh, Node, load, parse};
