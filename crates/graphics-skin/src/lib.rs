//! Skins (try-3D-modelling-engines' ask T4): a skin's joints (nodes of a tree) with
//! the inverse bind matrices that take a mesh from where it was bound to
//! each joint's frame; each vertex weighted to up to four joints; the
//! joint matrices of a pose; and skinning on the CPU, the reference the
//! GPU pass (graphics-skinning) is held to. No GPU: everything is
//! unit-tested.

mod deform;
mod influence;
mod skin;

pub use deform::skinned;
pub use influence::Influence;
pub use skin::Skin;
