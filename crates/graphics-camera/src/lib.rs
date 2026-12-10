//! Cameras for X_eTaL-graphics: the turning cube's view, a
//! first-person eye, the uniforms the shaders read (graphics-math
//! re-exports them), and the surfaces lit things have. Right-handed, Y up, depth 0..1 as wgpu expects; no
//! GPU, so everything is unit-tested.
mod camera;
mod first_person;
mod sight;
mod surface;
mod view;

pub use camera::{CameraUniforms, cube_model, look_at, mvp, perspective};
pub use first_person::{FirstPerson, PITCH_LIMIT_DEG, Walk};
pub use surface::{Surface, draw_order};
pub use view::{Camera, View};
