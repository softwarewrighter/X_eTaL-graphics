//! The lights' buffers, and their bind group (Lights::layout's).

use wgpu::util::DeviceExt;

use crate::Lights;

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

pub(crate) fn group(device: &wgpu::Device, buffers: [&wgpu::Buffer; 4]) -> wgpu::BindGroup {
    let layout = Lights::layout(device);
    let entries: Vec<wgpu::BindGroupEntry> = buffers
        .iter()
        .enumerate()
        .map(|(k, b)| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: b.as_entire_binding(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("lights"),
        layout: &layout,
        entries: &entries,
    })
}
