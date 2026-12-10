//! The wgpu renderer of X_eTaL-graphics (plan P2): the only
//! production renderer. Backend selection and adapter discovery, a
//! device headless or for a window, one Renderer shared by offscreen
//! targets (read back to RGBA8) and window surfaces.

mod gpu;
mod gpu_open;
mod readback;
mod render;
mod surface;
mod surface_config;

pub use gpu::{Display, Gpu};
pub use graphics_probe::{
    capabilities_of, features_of, key_limits_of, probe, probe_backends, wgpu_backends,
};
pub use graphics_scenes::{Blit, FieldParams, Filter, RoomsParams, Scene, SceneParams};
pub use readback::{Readback, extent, wait};
pub use render::{CLEAR, DEPTH_FORMAT, FORMAT, Renderer, depth_view, render};
pub use surface::{Frame, WindowSurface};
pub use surface_config::{pick_format, present_mode, render_format, surface_size};
