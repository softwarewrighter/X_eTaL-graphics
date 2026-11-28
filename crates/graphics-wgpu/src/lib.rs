//! The wgpu renderer of X_eTaL-graphics (plan P2): the only
//! production renderer. It grows step by step: backend selection now,
//! adapters, offscreen and windowed rendering next.

mod select;

pub use select::wgpu_backends;
