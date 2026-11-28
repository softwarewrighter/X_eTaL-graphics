//! Camera math and meshes for X_eTaL-graphics: right-handed, Y up,
//! depth 0..1 as wgpu expects. No GPU: everything is unit-tested.

mod camera;
mod mesh;

pub use camera::{CameraUniforms, cube_model, look_at, mvp, perspective};
pub use mesh::{Vertex, cube_mesh};
