//! The instanced pipeline: the lit mesh's vertices (lit.wgsl's layout)
//! and a row an instance (instanced.wgsl): x y z, yaw, scale, r g b,
//! or a full transform (x y z, a quaternion, three scales, r g b).

use graphics_arrays::row_bytes;
use graphics_math::Vertex;
use graphics_scenes::{Materials, surface_states};

const SHADER: &str = concat!(
    include_str!("../../../shaders/wgsl/instanced.wgsl"),
    include_str!("../../../shaders/wgsl/lib/shade.wgsl"),
    include_str!("../../../shaders/wgsl/lib/lights.wgsl"),
    include_str!("../../../shaders/wgsl/lib/maps.wgsl")
);

/// A lit mesh's vertex (lit.wgsl's layout).
pub const VERTEX: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2, 4 => Uint32, 9 => Float32x4
];
/// A row: x y z, yaw, scale, r g b.
pub const YAW: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![5 => Float32x3, 6 => Float32, 7 => Float32, 8 => Float32x3];
/// A full-transform row: x y z, a quaternion, three scales, r g b.
pub const TRANSFORM: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![5 => Float32x3, 6 => Float32x4, 7 => Float32x3, 8 => Float32x3];

/// The opaque and blended pipelines for rows of the layout `full`
/// names, sharing one bind group layout (returned, for the set's bind
/// groups).
pub(crate) fn pipelines(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    full: bool,
) -> ([wgpu::RenderPipeline; 2], wgpu::BindGroupLayout) {
    let layout = Materials::layout(device);
    let shared = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("instanced"),
        bind_group_layouts: &[Some(&layout), Some(&graphics_lights::layout(device))],
        immediate_size: 0,
    });
    let both = [false, true].map(|blend| pipeline(device, (format, &shared), full, blend));
    (both, layout)
}

/// The pipeline for rows of either layout (`full`: full transforms),
/// with `layout`, opaque or blended without writing depth.
fn pipeline(
    device: &wgpu::Device,
    (format, layout): (wgpu::TextureFormat, &wgpu::PipelineLayout),
    full: bool,
    blend: bool,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("instanced.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let vertices = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &VERTEX,
    };
    let rows = wgpu::VertexBufferLayout {
        array_stride: row_bytes(full) as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: if full { &TRANSFORM } else { &YAW },
    };
    let (depth, target) = surface_states(format, blend);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("instanced"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some(if full { "vs_full" } else { "vs_main" }),
            compilation_options: Default::default(),
            buffers: &[Some(vertices), Some(rows)],
        },
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(depth),
        multisample: graphics_targets::multisample(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(target)],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// An instance buffer for `capacity` rows of the layout `full` names,
/// written later.
pub(crate) fn row_buffer(device: &wgpu::Device, capacity: usize, full: bool) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("instances"),
        size: (capacity * row_bytes(full)) as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
