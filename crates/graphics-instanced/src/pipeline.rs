//! The instanced pipeline: the lit mesh's vertices (lit.wgsl's layout)
//! and a row an instance (instanced.wgsl): x y z, yaw, scale, r g b,
//! or a full transform (x y z, a quaternion, three scales, r g b).

use graphics_arrays::row_bytes;
use graphics_math::Vertex;
use graphics_scenes::depth_state;

const SHADER: &str = include_str!("../../../shaders/wgsl/instanced.wgsl");

/// The pipeline for rows of either layout (`full`: full transforms).
pub(crate) fn pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    full: bool,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("instanced.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let vertices = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2, 4 => Uint32
        ],
    };
    let yaw = wgpu::vertex_attr_array![5 => Float32x3, 6 => Float32, 7 => Float32, 8 => Float32x3];
    let transform =
        wgpu::vertex_attr_array![5 => Float32x3, 6 => Float32x4, 7 => Float32x3, 8 => Float32x3];
    let rows = wgpu::VertexBufferLayout {
        array_stride: row_bytes(full) as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: if full { &transform } else { &yaw },
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("instanced"),
        layout: None,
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
        depth_stencil: Some(depth_state(true)),
        multisample: graphics_targets::multisample(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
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
