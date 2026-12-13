//! The shadow maps: the sun's cascades (one layer each) and the faces
//! of the lights that cast shadows (six layers each), depth textures
//! the shadow passes draw into and lit shaders compare against; and
//! the matrix each layer is drawn with. With shadows off each map is
//! one texel.

use glam::Mat4;
use graphics_cascades::{CASCADES, Sun};

use crate::buffers::buffer;

/// The sun's maps are this many texels across, a light's faces this many.
pub const SUN_SIZE: u32 = 2048;
pub const POINT_SIZE: u32 = 512;
/// The most lights that cast shadows in one set.
pub const MOST_CASTERS: usize = 8;
/// Bytes between layers' matrices (the dynamic offset alignment).
const STRIDE: u64 = 256;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub struct ShadowMaps {
    /// Whether the sun casts shadows, and how many lights do.
    pub sun: bool,
    pub casters: usize,
    pub(crate) sun_map: wgpu::TextureView,
    pub(crate) point_map: wgpu::TextureView,
    /// The sun's layers, then the faces' (one view each).
    layers: Vec<wgpu::TextureView>,
    views: wgpu::Buffer,
    view_group: wgpu::BindGroup,
    pub(crate) faces: wgpu::Buffer,
    pub(crate) sampler: wgpu::Sampler,
}

impl ShadowMaps {
    /// Maps for the sun (if `sun`) and `casters` lights.
    pub fn new(device: &wgpu::Device, sun: bool, casters: usize) -> Self {
        let (sun_texture, sun_map) = texture(device, SUN_SIZE, CASCADES, sun);
        let (point_texture, point_map) = texture(device, POINT_SIZE, 6 * casters, casters > 0);
        let layer = |t: &wgpu::Texture, k: usize| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: k as u32,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        let suns = if sun { CASCADES } else { 0 };
        let layers: Vec<wgpu::TextureView> = (0..suns)
            .map(|k| layer(&sun_texture, k))
            .chain((0..6 * casters).map(|k| layer(&point_texture, k)))
            .collect();
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let views = buffer(
            device,
            &vec![0u8; STRIDE as usize * layers.len().max(1)],
            usage,
        );
        let view_group = view_group(device, &views);
        let storage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let faces = buffer(device, &vec![0u8; 64 * (6 * casters).max(1)], storage);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadows"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        ShadowMaps {
            sun,
            casters,
            sun_map,
            point_map,
            layers,
            views,
            view_group,
            faces,
            sampler,
        }
    }

    /// The layout of the group a shadow pass takes as group 1: the
    /// layer's matrix, at a dynamic offset.
    pub fn view_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow views"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(64),
                },
                count: None,
            }],
        })
    }

    /// Each layer to draw: its view, the view group and its offset.
    pub fn layers(&self) -> impl Iterator<Item = (&wgpu::TextureView, &wgpu::BindGroup, u32)> {
        self.layers
            .iter()
            .enumerate()
            .map(|(k, v)| (v, &self.view_group, (k as u64 * STRIDE) as u32))
    }

    /// Send the layers' matrices (the sun's, then `faces`): the bytes.
    pub(crate) fn write(&self, queue: &wgpu::Queue, sun: Option<&Sun>, faces: &[Mat4]) -> u64 {
        let suns = sun.map_or(&[][..], |s| &s.matrices[..]);
        let mut bytes = vec![0u8; STRIDE as usize * self.layers.len()];
        for (k, m) in suns.iter().chain(faces).enumerate().take(self.layers.len()) {
            let at = k * STRIDE as usize;
            bytes[at..at + 64].copy_from_slice(bytemuck::cast_slice(&m.to_cols_array()));
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.views, 0, &bytes);
        }
        if !faces.is_empty() {
            let all: Vec<[f32; 16]> = faces.iter().map(Mat4::to_cols_array).collect();
            queue.write_buffer(&self.faces, 0, bytemuck::cast_slice(&all));
        }
        (bytes.len() + 64 * faces.len()) as u64
    }
}

/// A depth texture `size` across with `layers` layers (one texel and
/// one layer when not `used`), and its view as an array.
fn texture(
    device: &wgpu::Device,
    size: u32,
    layers: usize,
    used: bool,
) -> (wgpu::Texture, wgpu::TextureView) {
    let (size, layers) = if used { (size, layers as u32) } else { (1, 1) };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shadow map"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: layers,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    (texture, view)
}

/// The group a shadow pass binds `views` (a matrix a layer) through, a
/// layer at a time by its dynamic offset.
fn view_group(device: &wgpu::Device, views: &wgpu::Buffer) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("shadow views"),
        layout: &ShadowMaps::view_layout(device),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: views,
                offset: 0,
                size: wgpu::BufferSize::new(64),
            }),
        }],
    })
}
