//! Texture arrays with their samplers: the surfaces' materials (a layer
//! per graphics-image `Pattern`, in `Material` order) or the sprites'
//! art; every mip level uploaded, and a sampler for each `Filter`; and
//! the plain texture maps (graphics-maps) of a mesh without its own.

use graphics_image::{Pattern, Rgba8, mip_chain};
use graphics_maps::Maps;

use crate::Filter;

/// Texels a side of every texture layer.
pub const TEXTURE_SIDE: u32 = 64;

pub struct Materials {
    view: wgpu::TextureView,
    nearest: wgpu::Sampler,
    linear: wgpu::Sampler,
    plain: Maps,
}

impl Materials {
    /// Make every pattern and upload it with its mipmaps.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let layers = Pattern::ALL.map(|p| p.image(TEXTURE_SIDE));
        Materials::from_layers((device, queue), "materials", &layers)
    }

    /// An array of `layers` (square, the same size), with mipmaps.
    pub fn from_layers(
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        label: &str,
        layers: &[Rgba8],
    ) -> Self {
        let side = layers.first().map_or(1, |l| l.size.width);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: layers.len().max(1) as u32,
            },
            mip_level_count: side.ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        upload(queue, &texture, layers);
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        Materials {
            view,
            nearest: sampler(device, Filter::Nearest),
            linear: sampler(device, Filter::Linear),
            plain: Maps::plain(device, queue),
        }
    }

    /// The maps of a mesh without its own: every one plain.
    pub fn plain(&self) -> &Maps {
        &self.plain
    }

    /// The layout `bind`'s groups have, for pipelines that share it:
    /// the camera uniforms (binding 0), the texture array (1) and its
    /// sampler (2), as lit.wgsl and instanced.wgsl declare them, and the
    /// five texture maps (3 to 7) lib/maps.wgsl declares.
    pub fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let both = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        let uniform = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let texture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
        };
        let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let map = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let mut entries = vec![
            entry(0, both, uniform),
            entry(1, wgpu::ShaderStages::FRAGMENT, texture),
            entry(2, wgpu::ShaderStages::FRAGMENT, sampler),
        ];
        entries.extend((3..8).map(|b| entry(b, wgpu::ShaderStages::FRAGMENT, map)));
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lit"),
            entries: &entries,
        })
    }

    /// A bind group of `layout`: the camera `uniforms`, the textures,
    /// the sampler for `filter`, and `maps` (for `layout`'s groups; none
    /// for a layout without them, as the sprites').
    pub fn bind(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        (uniforms, maps): (&wgpu::Buffer, Option<&Maps>),
        filter: Filter,
    ) -> wgpu::BindGroup {
        let sampler = match filter {
            Filter::Nearest => &self.nearest,
            Filter::Linear => &self.linear,
        };
        let mut entries = vec![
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
        ];
        let views = maps.map(|m| m.views.iter()).into_iter().flatten();
        entries.extend(views.zip(3..).map(|(view, binding)| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        }));
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(filter.name()),
            layout,
            entries: &entries,
        })
    }
}

/// Every layer, every mip level, into `texture`.
fn upload(queue: &wgpu::Queue, texture: &wgpu::Texture, layers: &[Rgba8]) {
    for (layer, base) in layers.iter().enumerate() {
        for (level, image) in mip_chain(base).iter().enumerate() {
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
