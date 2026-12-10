//! The scenes X_eTaL-graphics draws: each owns its pipeline, buffers
//! and shader, is built for one color format, and draws into a render
//! pass with a depth attachment, reporting what the draw cost.

mod blit;
mod lit;
mod materials;
mod sprite_art;
mod sprites;
mod triangle;

pub use blit::Blit;
pub use graphics_scene::{FieldParams, Filter, RoomsParams, Scene, SceneParams};
pub use lit::LitMesh;
pub use materials::{Materials, TEXTURE_SIDE};
pub use sprite_art::{SPRITE_KINDS, sprite_image, sprite_size};
pub use sprites::Sprites;
pub use triangle::Triangle;

pub use graphics_targets::DEPTH_FORMAT;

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

/// The depth and color target of a lit pipeline: opaque (writing depth,
/// replacing the color), or blended over what is behind (testing depth
/// without writing it), as a translucent surface is drawn.
pub fn surface_states(
    format: wgpu::TextureFormat,
    blend: bool,
) -> (wgpu::DepthStencilState, wgpu::ColorTargetState) {
    let depth = wgpu::DepthStencilState {
        depth_write_enabled: Some(!blend),
        ..depth_state(true)
    };
    let target = wgpu::ColorTargetState {
        blend: blend.then_some(wgpu::BlendState::ALPHA_BLENDING),
        ..format.into()
    };
    (depth, target)
}
