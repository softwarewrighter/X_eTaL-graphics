//! The operations an X_eTaL program drives (plan P8), as a Rust API
//! the graphics extension wraps one function each. Everything crosses
//! as Ints, Floats and arrays of them: resources are Int ids from
//! graphics-ids, checked for kind and generation on every use; meshes,
//! grids, sprites and instances arrive as flat arrays; every misuse is an error
//! message, never a panic. Targets are offscreen; one may be shown in
//! a window whose surface the host makes (docs/plan.md P12).

mod camera;
mod create;
mod graphics;
mod instances;
mod present;
mod render;

pub use graphics::{Graphics, Metrics};
pub use graphics_arrays as arrays;
pub use graphics_controls::{CONTROL_KEYS, Controls};
pub use graphics_rigs::Trees;
pub use graphics_tree::{JOINT_FLOATS, split_rows};
