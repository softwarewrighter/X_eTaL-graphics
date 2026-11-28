//! The cube: indexed geometry, a uniform buffer with the camera, a
//! depth test, Lambert shading.

use graphics_math::{CameraUniforms, Vertex, cube_mesh};
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

use crate::depth_state;

const SHADER: &str = include_str!("../../../shaders/wgsl/cube.wgsl");

pub struct Cube {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl Cube {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let (mesh, index_list) = cube_mesh();
        let buffer = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let vertices = buffer(
            "cube vertices",
            bytemuck::cast_slice(&mesh),
            wgpu::BufferUsages::VERTEX,
        );
        let indices = buffer(
            "cube indices",
            bytemuck::cast_slice(&index_list),
            wgpu::BufferUsages::INDEX,
        );
        let initial = CameraUniforms::cube(0.0, 1.0);
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let uniforms = buffer("cube camera", bytemuck::bytes_of(&initial), usage);
        let pipeline = pipeline(device, format);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cube camera"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let index_count = index_list.len() as u32;
        Cube {
            pipeline,
            vertices,
            indices,
            index_count,
            uniforms,
            bind_group,
        }
    }

    /// Upload the camera for `degrees` and `aspect` (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, degrees: f32, aspect: f32) -> FrameCounters {
        let camera = CameraUniforms::cube(degrees, aspect);
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&camera));
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: size_of::<CameraUniforms>() as u64,
        }
    }

    /// Record the draw into an open render pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> FrameCounters {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}

fn pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cube.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let layout = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3],
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cube"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(layout)],
        },
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(depth_state(true)),
        multisample: wgpu::MultisampleState::default(),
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
