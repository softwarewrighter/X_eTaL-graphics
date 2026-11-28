//! The wgpu renderer of X_eTaL-graphics (plan P2): the only
//! production renderer. It grows step by step: backend selection and
//! adapter discovery now, offscreen and windowed rendering next.

mod convert;
mod probe;
mod select;

pub use convert::{capabilities_of, features_of, key_limits_of};
pub use probe::{probe, probe_backends};
pub use select::wgpu_backends;
