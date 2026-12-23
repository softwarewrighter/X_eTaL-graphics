//! Node trees (try-3D-modelling-engines' ask T2): parts in a tree, each carried by its
//! parent, as rigs and glTF scenes are built. A tree is made once (each
//! node's parent and rest transform, and optionally a joint a node);
//! a frame then gives every node's local transform, or every joint's
//! angle, and the tree composes them into the world transforms drawn
//! (and kept whole, for skinning).
//! No GPU: everything is unit-tested.

mod joint;
mod pose;
mod posed;
mod tree;

pub use joint::JOINT_FLOATS;
pub use posed::Posed;
pub use tree::{Tree, split_rows};
