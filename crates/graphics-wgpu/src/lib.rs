//! The wgpu renderer of X_eTaL-graphics (plan P2): the only
//! production renderer. Backend selection and adapter discovery, a
//! device headless or for a window, one Renderer shared by offscreen
//! targets (read back to RGBA8) and window surfaces.

mod convert;
mod gpu;
mod probe;
mod readback;
mod render;
mod surface;
mod surface_config;

pub use convert::{capabilities_of, features_of, key_limits_of};
pub use gpu::{Display, Gpu};
pub use graphics_scenes::{Blit, FieldParams, Filter, Scene, SceneParams};
pub use probe::{probe, probe_backends, wgpu_backends};
pub use readback::{Readback, extent, wait};
pub use render::{CLEAR, DEPTH_FORMAT, FORMAT, Renderer, depth_view, render};
pub use surface::{Frame, WindowSurface};
pub use surface_config::{pick_format, present_mode, render_format, surface_size};
