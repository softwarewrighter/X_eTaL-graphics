//! What the GPUs offer, asked of wgpu without opening a device: the
//! adapters of each backend, their features and limits in
//! graphics-core's terms (graphics-wgpu re-exports these).
mod convert;
mod probe;

pub use convert::{capabilities_of, features_of, key_limits_of};
pub use probe::{probe, probe_backends, wgpu_backends};
