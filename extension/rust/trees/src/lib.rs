//! The graphics extension's node-tree functions (try-sculta's asks T2
//! and T3), which it binds as `tree`, `pose`, `gltf`, `node` and `rest`.

mod trees;

pub use trees::{gltf, node, pose, rest, tree};
