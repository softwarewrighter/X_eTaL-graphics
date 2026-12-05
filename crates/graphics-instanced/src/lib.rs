//! Instances of a lit mesh drawn in one instanced call: a row each
//! (graphics-arrays' INSTANCE_FLOATS: x y z, yaw, scale, r g b) in one
//! instance buffer, written in place and in part as instances move;
//! and the instancing scene's field of cubes.

mod field;
mod instances;
mod pipeline;

pub use field::Field;
pub use instances::Instances;
