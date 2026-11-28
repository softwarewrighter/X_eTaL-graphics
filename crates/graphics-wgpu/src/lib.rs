//! The wgpu renderer of X_eTaL-graphics (plan P2): the only
//! production renderer. Backend selection, adapter discovery, a
//! headless device and offscreen rendering read back to RGBA8.

mod convert;
mod gpu;
mod probe;
mod render;
mod triangle;

pub use convert::{capabilities_of, features_of, key_limits_of};
pub use gpu::Gpu;
pub use probe::{probe, probe_backends, wgpu_backends};
pub use render::{CLEAR, FORMAT, Scene, render};
