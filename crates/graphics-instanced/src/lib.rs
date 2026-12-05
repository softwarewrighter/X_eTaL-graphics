//! Instances of a lit mesh drawn in one instanced call: a row each
//! (graphics-arrays' INSTANCE_FLOATS: x y z, yaw, scale, r g b) in one
//! instance buffer, written in place and in part as instances move.

mod instances;
mod pipeline;

pub use instances::Instances;
