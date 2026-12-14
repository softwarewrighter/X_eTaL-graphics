//! The lights' buffers, and their bind group as lit shaders take it.

use wgpu::util::DeviceExt;

use crate::around::Surroundings;
use crate::maps::ShadowMaps;

pub(crate) fn buffer(
    device: &wgpu::Device,
    contents: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("lights"),
        contents,
        usage,
    })
}

/// The layout lit pipelines take as group 1: the frame (0), the lights
/// (1), the clusters' ranges (2) and light numbers (3), the casting
/// lights' face matrices (4), the sun's maps (5), the faces' maps (6),
/// the sampler that compares against them (7), and the environment's
/// levels (8), its irradiance (9) and their sampler (10).
pub fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    };
    let buffer = |ty| wgpu::BindingType::Buffer {
        ty,
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let read = buffer(wgpu::BufferBindingType::Storage { read_only: true });
    let map = wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Depth,
        view_dimension: wgpu::TextureViewDimension::D2Array,
        multisampled: false,
    };
    let around = wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("lights"),
        entries: &[
            entry(0, buffer(wgpu::BufferBindingType::Uniform)),
            entry(1, read),
            entry(2, read),
            entry(3, read),
            entry(4, read),
            entry(5, map),
            entry(6, map),
            entry(
                7,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
            ),
            entry(8, around),
            entry(9, around),
            entry(
                10,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    })
}

/// The group of `buffers` (frame, lights, ranges, numbers), `maps`
/// and the environment's (`around`).
pub(crate) fn group(
    device: &wgpu::Device,
    buffers: [&wgpu::Buffer; 4],
    (maps, around): (&ShadowMaps, &Surroundings),
) -> wgpu::BindGroup {
    let mut entries: Vec<wgpu::BindGroupEntry> = buffers
        .iter()
        .chain([&&maps.faces])
        .enumerate()
        .map(|(k, b)| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: b.as_entire_binding(),
        })
        .collect();
    entries.extend([
        wgpu::BindGroupEntry {
            binding: 5,
            resource: wgpu::BindingResource::TextureView(&maps.sun_map),
        },
        wgpu::BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::TextureView(&maps.point_map),
        },
        wgpu::BindGroupEntry {
            binding: 7,
            resource: wgpu::BindingResource::Sampler(&maps.sampler),
        },
        wgpu::BindGroupEntry {
            binding: 8,
            resource: wgpu::BindingResource::TextureView(&around.levels),
        },
        wgpu::BindGroupEntry {
            binding: 9,
            resource: wgpu::BindingResource::TextureView(&around.irradiance),
        },
        wgpu::BindGroupEntry {
            binding: 10,
            resource: wgpu::BindingResource::Sampler(&around.sampler),
        },
    ]);
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("lights"),
        layout: &layout(device),
        entries: &entries,
    })
}

/// Write `bytes` to the storage buffer `target`, made larger first
/// when they do not fit (then true: its bind group must be remade).
pub(crate) fn write(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    target: &mut wgpu::Buffer,
    bytes: &[u8],
) -> bool {
    let grown = bytes.len() as u64 > target.size();
    if grown {
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        *target = buffer(device, &vec![0u8; bytes.len().next_power_of_two()], usage);
    }
    if !bytes.is_empty() {
        queue.write_buffer(target, 0, bytes);
    }
    grown
}
