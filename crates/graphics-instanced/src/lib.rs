//! Instances of a lit mesh drawn in one instanced call: a row each
//! (graphics-arrays' INSTANCE_FLOATS: x y z, yaw, scale, r g b) in one
//! instance buffer, written in place and in part as instances move;
//! node trees drawn as such sets; and the instancing scene's field
//! of cubes.

mod field;
mod instances;
mod pipeline;
mod place;
mod rig;

pub use field::Field;
pub use instances::Instances;
pub use pipeline::{TRANSFORM, VERTEX, YAW};
pub use rig::Rig;
