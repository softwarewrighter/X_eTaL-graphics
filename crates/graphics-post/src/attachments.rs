//! What a frame of one size is drawn into and finished from: its
//! samples and depth (multisampled), the samples resolved, its ambient
//! occlusion, and the bloom's chain of halvings; with the passes' bind
//! groups over them.

use graphics_image::Size;

use crate::HDR;
use crate::pipes::{OCCLUDED, group};
use crate::post::Post;

/// The most bloom levels (the first half the frame's size).
const MOST_LEVELS: usize = 6;

pub struct Attachments {
    pub size: Size,
    samples: wgpu::TextureView,
    resolved: wgpu::TextureView,
    depth: wgpu::TextureView,
    pub(crate) occluded: wgpu::TextureView,
    /// The bloom's levels, each half the last.
    pub(crate) levels: Vec<wgpu::TextureView>,
    pub(crate) occlusion: wgpu::BindGroup,
    /// Level k's halving from the level before it (the frame for 0).
    pub(crate) down: Vec<wgpu::BindGroup>,
    /// Level k spread over level k - 1 (none for 0).
    pub(crate) up: Vec<wgpu::BindGroup>,
    pub(crate) composite: wgpu::BindGroup,
}

/// How many bloom levels a frame of `size` has: a halving each, to at
/// most 6, none under a texel.
pub fn bloom_levels(size: Size) -> usize {
    let half = (size.width / 2).max(1).min((size.height / 2).max(1));
    (1 + half.ilog2() as usize).min(MOST_LEVELS)
}

impl Attachments {
    pub fn new(device: &wgpu::Device, post: &Post, size: Size) -> Attachments {
        let draw = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let read = draw | wgpu::TextureUsages::TEXTURE_BINDING;
        let view = |format, samples, usage| {
            texture(device, (size, format), samples, usage).create_view(&Default::default())
        };
        let many = graphics_targets::SAMPLES;
        let samples = view(HDR, many, draw);
        let resolved = view(HDR, 1, read);
        let depth = view(graphics_targets::DEPTH_FORMAT, many, read);
        let occluded = view(OCCLUDED, 1, read);
        let levels = chain(device, size);
        let (down, up) = bloom_groups(device, post, (&resolved, &levels));
        let occlusion = group(
            device,
            &post.occlusion,
            &[
                post.occlusion_uniforms.as_entire_binding(),
                wgpu::BindingResource::TextureView(&depth),
            ],
        );
        let composite = group(
            device,
            &post.composite,
            &[
                post.finish_uniforms.as_entire_binding(),
                wgpu::BindingResource::TextureView(&resolved),
                wgpu::BindingResource::TextureView(&levels[0]),
                wgpu::BindingResource::TextureView(&occluded),
                wgpu::BindingResource::Sampler(&post.sampler),
            ],
        );
        Attachments {
            size,
            samples,
            resolved,
            depth,
            occluded,
            levels,
            occlusion,
            down,
            up,
            composite,
        }
    }

    /// A scene pass's color: the samples cleared to `clear`, drawn into,
    /// resolved for finishing.
    pub fn color(&self, clear: wgpu::Color) -> wgpu::RenderPassColorAttachment<'_> {
        graphics_targets::color(&self.samples, &self.resolved, clear)
    }

    /// A scene pass's depth: cleared, kept for the ambient occlusion.
    pub fn depth(&self) -> wgpu::RenderPassDepthStencilAttachment<'_> {
        wgpu::RenderPassDepthStencilAttachment {
            view: &self.depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }
    }
}

fn texture(
    device: &wgpu::Device,
    (size, format): (Size, wgpu::TextureFormat),
    sample_count: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("post"),
        size: wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

/// The bloom's levels for a frame of `size`: from half its size down,
/// a view each.
fn chain(device: &wgpu::Device, size: Size) -> Vec<wgpu::TextureView> {
    let count = bloom_levels(size);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bloom"),
        size: wgpu::Extent3d {
            width: (size.width / 2).max(1),
            height: (size.height / 2).max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: count as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: HDR,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    (0..count as u32)
        .map(|k| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                base_mip_level: k,
                mip_level_count: Some(1),
                ..Default::default()
            })
        })
        .collect()
}

/// The bloom's bind groups over `levels`: each level halved from the
/// one before (the frame, `resolved`, for the first), and each spread
/// over the one above.
fn bloom_groups(
    device: &wgpu::Device,
    post: &Post,
    (resolved, levels): (&wgpu::TextureView, &[wgpu::TextureView]),
) -> (Vec<wgpu::BindGroup>, Vec<wgpu::BindGroup>) {
    let source = |pipeline, v: &wgpu::TextureView| {
        use wgpu::BindingResource::{Sampler, TextureView};
        group(device, pipeline, &[TextureView(v), Sampler(&post.sampler)])
    };
    let down = (0..levels.len())
        .map(|k| source(&post.down, if k == 0 { resolved } else { &levels[k - 1] }))
        .collect();
    let up = levels.iter().map(|v| source(&post.up, v)).collect();
    (down, up)
}
