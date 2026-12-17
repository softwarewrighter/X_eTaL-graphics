//! glTF 2.0 binaries (GLB) read into what the renderer draws (try-sculta's
//! ask T3): its meshes, each once however many nodes draw it, with base
//! color, metal-roughness and emissive from their materials and their
//! textures as maps (base color, metal-roughness, emissive, normal,
//! occlusion: the GLB's PNG and JPEG images, through TEXCOORD_0; TANGENT
//! read, or computed for a normal map); and its nodes, parents first,
//! each with its name, parent, mesh and rest transform, ready to make a
//! node tree. Samplers are the renderer's (repeating, filtered as it
//! draws). What is not supported yet (skins, required extensions, lines
//! and points, a second set of texture coordinates, images outside the
//! GLB, a base color map with alpha) is an error naming it. No GPU:
//! everything is unit-tested.

mod bake;
mod maps;
mod mesh;
mod model;
mod nodes;
mod tangents;

pub use maps::Maps;
pub use model::{Model, ModelMesh, Node, load, parse};
