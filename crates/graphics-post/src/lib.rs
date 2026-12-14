//! A frame drawn in high dynamic range (HDR, half floats), finished
//! for the screen: ambient occlusion from its depth (SSAO), bloom (its
//! light spread over a chain of halvings), exposure and tonemapping
//! (Khronos PBR Neutral). Scenes draw into an Attachments' samples and
//! depth; `Post::finish` writes the finished frame to a target of any
//! color format. Without settings the frame is copied as it is.

mod attachments;
mod passes;
mod pipes;
mod post;
mod settings;

pub use attachments::{Attachments, bloom_levels};
pub use post::Post;
pub use settings::Settings;

/// The color format scenes draw into before they are finished.
pub const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
