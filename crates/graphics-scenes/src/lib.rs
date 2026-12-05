//! The scenes X_eTaL-graphics draws: each owns its pipeline, buffers
//! and shader, is built for one color format, and draws into a render
//! pass with a depth attachment, reporting what the draw cost.

mod blit;
mod lit;
mod materials;
mod scene;
mod sprite_art;
mod sprites;
mod triangle;

pub use blit::Blit;
pub use lit::LitMesh;
pub use materials::{Materials, TEXTURE_SIDE};
pub use scene::{FieldParams, Filter, Scene, SceneParams};
pub use sprite_art::{SPRITE_KINDS, sprite_image, sprite_size};
pub use sprites::Sprites;
pub use triangle::Triangle;

/// The depth format of every target scenes draw into.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Depth testing as a scene needs it: tested and written (`true`), or
/// ignored by flat 2D scenes that share the pass's depth attachment.
pub fn depth_state(test: bool) -> wgpu::DepthStencilState {
    let compare = if test {
        wgpu::CompareFunction::Less
    } else {
        wgpu::CompareFunction::Always
    };
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(test),
        depth_compare: Some(compare),
        stencil: Default::default(),
        bias: Default::default(),
    }
}
