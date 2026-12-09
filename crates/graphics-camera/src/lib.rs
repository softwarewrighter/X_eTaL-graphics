//! Cameras for X_eTaL-graphics: the turning cube's view, a
//! first-person eye, and the uniforms the shaders read (graphics-math
//! re-exports them). Right-handed, Y up, depth 0..1 as wgpu expects; no
//! GPU, so everything is unit-tested.
mod camera;
mod first_person;
mod sight;

pub use camera::{CameraUniforms, cube_model, look_at, mvp, perspective};
pub use first_person::{FirstPerson, PITCH_LIMIT_DEG, Walk};
