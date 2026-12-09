//! glTF 2.0 binaries (GLB) read into what the renderer draws (try-forma's
//! ask T3): its meshes, each once however many nodes draw it, with base
//! color and emissive from their materials; and its nodes, parents
//! first, each with its name, parent, mesh and rest transform, ready to
//! make a node tree. What is not supported yet (textures, skins,
//! required extensions, lines and points) is an error naming it. No
//! GPU: everything is unit-tested.

mod mesh;
mod model;
mod nodes;

pub use model::{Model, ModelMesh, Node, load, parse};
