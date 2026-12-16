//! The five maps, made from images or plain.

use graphics_image::{Rgba8, Size, mip_chain, mip_chain_linear};

/// A kind of map: its name, whether it is sRGB color, and its plain
/// texel (what changes nothing).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapKind {
    pub name: &'static str,
    pub srgb: bool,
    pub plain: [u8; 4],
}

/// The maps in binding order (3 to 7).
pub const MAP_KINDS: [MapKind; 5] = [
    MapKind {
        name: "base color",
        srgb: true,
        plain: [255; 4],
    },
    MapKind {
        name: "metal-roughness",
        srgb: false,
        plain: [255; 4],
    },
    MapKind {
        name: "emissive",
        srgb: true,
        plain: [255; 4],
    },
    MapKind {
        name: "normal",
        srgb: false,
        plain: [128, 128, 255, 255],
    },
    MapKind {
        name: "occlusion",
        srgb: false,
        plain: [255; 4],
    },
];

/// The five maps' views, in `MAP_KINDS` order.
#[derive(Clone, Debug)]
pub struct Maps {
    pub views: [wgpu::TextureView; 5],
}

impl Maps {
    /// Every map plain.
    pub fn plain(device: &wgpu::Device, queue: &wgpu::Queue) -> Maps {
        Maps {
            views: MAP_KINDS.map(|kind| {
                let image = Rgba8 {
                    size: Size::new(1, 1),
                    data: kind.plain.to_vec(),
                };
                texture((device, queue), kind, &image)
            }),
        }
    }

    /// The maps from `images` (in `MAP_KINDS` order; None: plain), each
    /// uploaded with its mipmaps; an image larger than the device takes
    /// is an error naming its kind.
    pub fn new(
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        images: [Option<&Rgba8>; 5],
    ) -> Result<Maps, String> {
        let most = device.limits().max_texture_dimension_2d;
        let plain = Maps::plain(device, queue);
        let mut views = plain.views;
        for ((view, kind), image) in views.iter_mut().zip(MAP_KINDS).zip(images) {
            let Some(image) = image else { continue };
            let (w, h) = (image.size.width, image.size.height);
            if w > most || h > most {
                return Err(format!(
                    "the {} map is {w}x{h}, larger than this GPU's {most} a side",
                    kind.name
                ));
            }
            *view = texture((device, queue), kind, image);
        }
        Ok(Maps { views })
    }
}

/// `image` as a `kind` texture with its mipmaps; its view.
fn texture(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    kind: MapKind,
    image: &Rgba8,
) -> wgpu::TextureView {
    let levels = match kind.srgb {
        true => mip_chain(image),
        false => mip_chain_linear(image),
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(kind.name),
        size: wgpu::Extent3d {
            width: image.size.width,
            height: image.size.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: match kind.srgb {
            true => wgpu::TextureFormat::Rgba8UnormSrgb,
            false => wgpu::TextureFormat::Rgba8Unorm,
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (level, image) in levels.iter().enumerate() {
        let (width, height) = (image.size.width, image.size.height);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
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
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}
