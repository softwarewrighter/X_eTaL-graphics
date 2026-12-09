//! Lit meshes (the cube, the walk scene's level): indexed geometry, a
//! uniform buffer with the camera, the materials' textures, a depth
//! test, Lambert shading.

use graphics_math::{CameraUniforms, Indices, Vertex};
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

use crate::{Filter, Materials, depth_state};

const SHADER: &str = include_str!("../../../shaders/wgsl/lit.wgsl");

pub struct LitMesh {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    indices: (wgpu::Buffer, wgpu::IndexFormat),
    index_count: u32,
    uniforms: wgpu::Buffer,
    /// Light the mesh gives off (linear r g b), added after the lighting.
    pub glow: [f32; 3],
    /// One bind group a filter: nearest, linear.
    bind_groups: [wgpu::BindGroup; 2],
}

impl LitMesh {
    /// Upload `mesh` (named `label` in GPU tools) for `format` targets,
    /// textured from `materials`.
    pub fn new(
        (device, format): (&wgpu::Device, wgpu::TextureFormat),
        label: &str,
        (mesh, index_list): (Vec<Vertex>, impl Into<Indices>),
        materials: &Materials,
    ) -> Self {
        let buffer = |contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let vertices = buffer(bytemuck::cast_slice(&mesh), wgpu::BufferUsages::VERTEX);
        let index_list: Indices = index_list.into();
        let indices = (
            buffer(index_list.bytes(), wgpu::BufferUsages::INDEX),
            index_format(&index_list),
        );
        let initial = CameraUniforms::cube(0.0, 1.0);
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let uniforms = buffer(bytemuck::bytes_of(&initial), usage);
        let pipeline = pipeline(device, format);
        let layout = pipeline.get_bind_group_layout(0);
        let bind_groups = [Filter::Nearest, Filter::Linear]
            .map(|filter| materials.bind(device, &layout, &uniforms, filter));
        LitMesh {
            pipeline,
            vertices,
            indices,
            index_count: index_list.len() as u32,
            uniforms,
            glow: [0.0; 3],
            bind_groups,
        }
    }

    /// The mesh's vertex and index buffers (shared, not copied), the
    /// indices' format and count, for drawing it instanced.
    pub fn geometry(&self) -> (wgpu::Buffer, (wgpu::Buffer, wgpu::IndexFormat), u32) {
        (
            self.vertices.clone(),
            self.indices.clone(),
            self.index_count,
        )
    }

    /// Upload the camera (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        let camera = camera.with_glow(self.glow);
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&camera));
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: size_of::<CameraUniforms>() as u64,
        }
    }

    /// Record the draw into an open render pass, textures sampled by
    /// `filter`.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        pass.set_pipeline(&self.pipeline);
        let group = match filter {
            Filter::Nearest => &self.bind_groups[0],
            Filter::Linear => &self.bind_groups[1],
        };
        pass.set_bind_group(0, group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.0.slice(..), self.indices.1);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}

/// The index buffer format `indices` are written in.
fn index_format(indices: &Indices) -> wgpu::IndexFormat {
    match indices {
        Indices::Short(_) => wgpu::IndexFormat::Uint16,
        Indices::Long(_) => wgpu::IndexFormat::Uint32,
    }
}

fn pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("lit.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let layout = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2, 4 => Uint32
        ],
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("lit mesh"),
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
