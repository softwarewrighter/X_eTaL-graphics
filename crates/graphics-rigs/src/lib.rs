//! Node trees on the GPU (try-3D-modelling-engines' asks T2 and T3): a tree made from
//! a glTF model (graphics-gltf), its meshes loaded once; and the trees
//! of an open graphics seen as one thing, for the operations that load
//! them, find their nodes by name and read back their rest rows.

mod model;
mod trees;

pub use model::rig_from;
pub use trees::Trees;
