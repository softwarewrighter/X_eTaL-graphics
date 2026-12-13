//! The three depth-only pipelines: a lit mesh, a set with yaw rows, a
//! set with full transforms (shaders/wgsl/shadow.wgsl).

use graphics_arrays::row_bytes;
use graphics_instanced::{TRANSFORM, VERTEX, YAW};
use graphics_lights::ShadowMaps;
use graphics_math::Vertex;
use graphics_scenes::Materials;

const SHADER: &str = include_str!("../../../shaders/wgsl/shadow.wgsl");

/// Pushed back by this much (in depth units, and by the slope) so a
/// surface does not shadow itself.
const BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState {
    constant: 2,
    slope_scale: 2.0,
    clamp: 0.0,
};

/// The mesh, yaw-row and full-row pipelines, in that order.
pub(crate) fn pipelines(device: &wgpu::Device) -> [wgpu::RenderPipeline; 3] {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("shadow.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("shadows"),
        bind_group_layouts: &[
            Some(&Materials::layout(device)),
            Some(&ShadowMaps::view_layout(device)),
        ],
        immediate_size: 0,
    });
    let vertices = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &VERTEX,
    };
    let rows = |full: bool| wgpu::VertexBufferLayout {
        array_stride: row_bytes(full) as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: if full { &TRANSFORM } else { &YAW },
    };
    let make = |entry: &str, buffers: &[Option<wgpu::VertexBufferLayout>]| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                buffers,
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: BIAS,
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        })
    };
    [
        make("vs_mesh", &[Some(vertices.clone())]),
        make("vs_yaw", &[Some(vertices.clone()), Some(rows(false))]),
        make("vs_full", &[Some(vertices), Some(rows(true))]),
    ]
}
