//! The surfaces' textures: one 2D array texture, a layer per pattern
//! (graphics-image's `Pattern::ALL`, in `Material` order), every mip
//! level uploaded, and a sampler for each `Filter`.

use graphics_image::{Pattern, mip_chain};

use crate::Filter;

/// Texels a side of every texture layer.
pub const TEXTURE_SIDE: u32 = 64;

pub struct Materials {
    view: wgpu::TextureView,
    nearest: wgpu::Sampler,
    linear: wgpu::Sampler,
}

impl Materials {
    /// Make every pattern and upload it with its mipmaps.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let levels = mip_chain(&Pattern::Plain.image(TEXTURE_SIDE)).len() as u32;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("materials"),
            size: wgpu::Extent3d {
                width: TEXTURE_SIDE,
                height: TEXTURE_SIDE,
                depth_or_array_layers: Pattern::ALL.len() as u32,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        upload(queue, &texture);
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        Materials {
            view,
            nearest: sampler(device, Filter::Nearest),
            linear: sampler(device, Filter::Linear),
        }
    }

    /// A bind group for the lit-mesh shader: the camera `uniforms`, the
    /// textures, and the sampler for `filter`.
    pub(crate) fn bind(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniforms: &wgpu::Buffer,
        filter: Filter,
    ) -> wgpu::BindGroup {
        let sampler = match filter {
            Filter::Nearest => &self.nearest,
            Filter::Linear => &self.linear,
        };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(filter.name()),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }
}

/// Every pattern, every mip level, into its layer of `texture`.
fn upload(queue: &wgpu::Queue, texture: &wgpu::Texture) {
    for (layer, pattern) in Pattern::ALL.into_iter().enumerate() {
        for (level, image) in mip_chain(&pattern.image(TEXTURE_SIDE)).iter().enumerate() {
            let (width, height) = (image.size.width, image.size.height);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &image.data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
}

/// Repeating textures; nearest: square texels close up and the nearest
/// mip level far away (the early games' look); linear: smooth
/// (trilinear).
fn sampler(device: &wgpu::Device, filter: Filter) -> wgpu::Sampler {
    let (texel, mip) = match filter {
        Filter::Nearest => (wgpu::FilterMode::Nearest, wgpu::MipmapFilterMode::Nearest),
        Filter::Linear => (wgpu::FilterMode::Linear, wgpu::MipmapFilterMode::Linear),
    };
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(filter.name()),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: texel,
        min_filter: texel,
        mipmap_filter: mip,
        ..Default::default()
    })
}
