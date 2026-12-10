//! A frame's point lights on the GPU, for clustered forward shading:
//! the lights, each cluster's range and the light numbers it lists
//! (graphics-clusters makes them), bound as group 1 of every lit shader
//! (shaders/wgsl/lib/lights.wgsl reads them), and how strong the sun is
//! with them. With no lights and the full sun nothing is sent and a
//! lit shader adds nothing.

mod buffers;
mod lights;

pub use lights::Lights;
