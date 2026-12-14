//! The light from all around: a white ambient light of some strength,
//! or an environment's (graphics-environment) levels and irradiance on
//! the GPU, which lib/shade.wgsl looks up when a set has one.

use graphics_environment::{Environment, LEVELS, Level};

use crate::lights::Lights;

/// How strong the light from all around is unless it is set (as every
/// lit scene was lit before it could be).
pub const AMBIENT: f32 = 0.15;

/// An environment's maps (one texel each while there is none).
pub(crate) struct Surroundings {
    pub(crate) levels: wgpu::TextureView,
    pub(crate) irradiance: wgpu::TextureView,
    pub(crate) sampler: wgpu::Sampler,
    /// Whether they hold an environment.
    pub(crate) lit: bool,
}

impl Surroundings {
    /// No environment: one texel each, never read.
    pub(crate) fn none(device: &wgpu::Device) -> Surroundings {
        let one = [(1, 1)];
        Surroundings {
            levels: map(device, &one).create_view(&Default::default()),
            irradiance: map(device, &one).create_view(&Default::default()),
            sampler: sampler(device),
            lit: false,
        }
    }

    /// `environment`'s maps, sent.
    pub(crate) fn new(
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        environment: &Environment,
    ) -> Surroundings {
        let made = |levels: &[Level]| {
            let sizes: Vec<(usize, usize)> = levels.iter().map(|l| (l.width, l.height)).collect();
            let texture = map(device, &sizes);
            for (k, level) in levels.iter().enumerate() {
                send(queue, &texture, k, level);
            }
            texture.create_view(&Default::default())
        };
        Surroundings {
            levels: made(&environment.levels[..LEVELS.min(environment.levels.len())]),
            irradiance: made(std::slice::from_ref(&environment.irradiance)),
            sampler: sampler(device),
            lit: true,
        }
    }
}

impl Lights {
    /// Light things from `environment` all around them (diffuse and
    /// reflected, by roughness), or with None from a white light again.
    pub fn environment(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        environment: Option<&Environment>,
    ) {
        self.around = match environment {
            Some(e) => Surroundings::new((device, queue), e),
            None => Surroundings::none(device),
        };
        self.regroup(device);
    }
}

/// Repeating across, clamped up and down, blended between levels.
fn sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("surroundings"),
        address_mode_u: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

/// A texture with a level of each of `sizes` (each half the last), r g b
/// a in halves.
fn map(device: &wgpu::Device, sizes: &[(usize, usize)]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("surroundings"),
        size: extent(sizes[0]),
        mip_level_count: sizes.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn extent((width, height): (usize, usize)) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: width as u32,
        height: height as u32,
        depth_or_array_layers: 1,
    }
}

/// Send `level` into level `k` of `texture`.
fn send(queue: &wgpu::Queue, texture: &wgpu::Texture, k: usize, level: &Level) {
    let halves: Vec<u16> = level
        .texels
        .iter()
        .flatten()
        .map(|&c| half::f16::from_f32(c).to_bits())
        .collect();
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: k as u32,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(&halves),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(level.width as u32 * 8),
            rows_per_image: None,
        },
        extent((level.width, level.height)),
    );
}
