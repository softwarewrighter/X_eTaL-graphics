//! The triangle: one vertex buffer, one pipeline, vertex colors.

use bytemuck::{Pod, Zeroable};
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

const SHADER: &str = include_str!("../../../shaders/wgsl/triangle.wgsl");

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 3],
}

const VERTICES: [Vertex; 3] = [
    Vertex {
        position: [0.0, 0.7],
        color: [1.0, 0.0, 0.0],
    },
    Vertex {
        position: [-0.7, -0.6],
        color: [0.0, 1.0, 0.0],
    },
    Vertex {
        position: [0.7, -0.6],
        color: [0.0, 0.0, 1.0],
    },
];

/// The GPU objects that draw the triangle into one color format.
pub struct Triangle {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    count: u32,
}

impl Triangle {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let flat = VERTICES.map(|v| {
            [
                v.position[0],
                v.position[1],
                v.color[0],
                v.color[1],
                v.color[2],
            ]
        });
        Triangle::flat(device, format, &flat)
    }

    /// Flat triangles from x, y (clip space) and r, g, b a vertex; at
    /// least one triangle, three vertices each.
    pub fn flat(device: &wgpu::Device, format: wgpu::TextureFormat, xyrgb: &[[f32; 5]]) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("triangle.wgsl"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("triangle vertices"),
            contents: bytemuck::cast_slice(xyrgb),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let pipeline = pipeline(device, &module, format);
        Triangle {
            pipeline,
            vertices,
            count: xyrgb.len() as u32,
        }
    }

    /// Record the draw into an open render pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> FrameCounters {
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}

fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let layout = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3],
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("triangle"),
        layout: None,
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(layout)],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(crate::depth_state(false)),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}
