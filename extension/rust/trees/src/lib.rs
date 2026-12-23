//! The graphics extension's node-tree functions (try-3D-modelling-engines' asks T2
//! and T3), which it binds as `tree`, `pose`, `gltf`, `node` and `rest`.

mod trees;

pub use trees::{gltf, node, pose, rest, tree};
