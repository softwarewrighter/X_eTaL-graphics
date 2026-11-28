//! The wgpu renderer of X_eTaL-graphics (plan P2): the only
//! production renderer. Backend selection and adapter discovery, a
//! device headless or for a window, one Renderer shared by offscreen
//! targets (read back to RGBA8) and window surfaces.

mod convert;
mod gpu;
mod probe;
mod render;
mod surface;
mod triangle;

pub use convert::{capabilities_of, features_of, key_limits_of};
pub use gpu::{Display, Gpu};
pub use probe::{probe, probe_backends, wgpu_backends};
pub use render::{CLEAR, FORMAT, Renderer, Scene, render};
pub use surface::{Frame, WindowSurface, pick_format, present_mode, surface_size};
