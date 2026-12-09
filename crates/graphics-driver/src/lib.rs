//! Which Vulkan driver an adapter runs on, told from the driver strings
//! it reports (graphics-core re-exports it). GPU-free.
mod driver;

pub use driver::Driver;
