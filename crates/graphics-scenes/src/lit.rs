//! Lit meshes (the cube, the walk scene's level): indexed geometry, a
//! uniform buffer with the camera, the materials' textures, a depth
//! test, shaded by its surface (diffuse when plain, metal-roughness with
//! a material); drawn blended, without writing depth, when translucent.

use graphics_maps::Maps;
use graphics_math::{CameraUniforms, Indices, Surface, Vertex};
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

use crate::{Filter, Materials, surface_states};

const SHADER: &str = concat!(
    include_str!("../../../shaders/wgsl/lit.wgsl"),
    include_str!("../../../shaders/wgsl/lib/shade.wgsl"),
    include_str!("../../../shaders/wgsl/lib/lights.wgsl"),
    include_str!("../../../shaders/wgsl/lib/maps.wgsl")
);

pub struct LitMesh {
    /// Opaque, then blended (for a translucent surface).
    pipelines: [wgpu::RenderPipeline; 2],
    /// Its vertices: as uploaded, or a skinned mesh's posed ones
    /// (graphics-skinning writes them).
    pub vertices: wgpu::Buffer,
    indices: (wgpu::Buffer, wgpu::IndexFormat),
    index_count: u32,
    uniforms: wgpu::Buffer,
    /// How it answers the light: glow, material, alpha.
    pub surface: Surface,
    /// The mean of its vertices: where translucent meshes are sorted from.
    pub center: [f32; 3],
    /// One bind group a filter: nearest, linear.
    bind_groups: [wgpu::BindGroup; 2],
    /// Its texture maps, as made (None: the plain ones).
    pub maps: Option<Box<Maps>>,
}

impl LitMesh {
    /// Upload `mesh` (named `label` in GPU tools) for `format` targets,
    /// textured from `materials` and its own `maps`, if any.
    pub fn new(
        (device, format): (&wgpu::Device, wgpu::TextureFormat),
        label: &str,
        (mesh, index_list): (Vec<Vertex>, impl Into<Indices>),
        (materials, maps): (&Materials, Option<Maps>),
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
        // one layout, shared by both pipelines and the bind groups
        let layout = Materials::layout(device);
        let shared = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lit mesh"),
            bind_group_layouts: &[Some(&layout), Some(&graphics_lights::layout(device))],
            immediate_size: 0,
        });
        let pipelines = [false, true].map(|blend| pipeline(device, format, &shared, blend));
        let mapped = maps.as_ref().unwrap_or(materials.plain());
        let bind_groups = [Filter::Nearest, Filter::Linear]
            .map(|filter| materials.bind(device, &layout, (&uniforms, Some(mapped)), filter));
        let n = mesh.len().max(1) as f32;
        let sum = mesh
            .iter()
            .fold([0.0; 3], |a, v| [0, 1, 2].map(|i| a[i] + v.position[i]));
        LitMesh {
            pipelines,
            vertices,
            indices,
            index_count: index_list.len() as u32,
            uniforms,
            surface: Surface::default(),
            center: sum.map(|c| c / n),
            bind_groups,
            maps: maps.map(Box::new),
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
        let camera = camera.with_surface(&self.surface);
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&camera));
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: size_of::<CameraUniforms>() as u64,
        }
    }

    /// What it gives the shadow passes: nothing when translucent
    /// (light passes through).
    pub fn caster(&self) -> Option<graphics_lights::Caster<'_>> {
        (!self.surface.translucent()).then(|| graphics_lights::Caster {
            group: &self.bind_groups[0],
            vertices: &self.vertices,
            indices: (&self.indices.0, self.indices.1),
            index_count: self.index_count,
            rows: None,
        })
    }

    /// Record the draw into an open render pass, textures sampled by
    /// `filter`.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        pass.set_pipeline(&self.pipelines[usize::from(self.surface.translucent())]);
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

/// The lit pipeline with `layout`, opaque or blended over what is
/// behind without writing depth.
fn pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    layout: &wgpu::PipelineLayout,
    blend: bool,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("lit.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let vertex_layout = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2, 4 => Uint32,
            9 => Float32x4
        ],
    };
    let (depth, target) = surface_states(format, blend);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("lit mesh"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(vertex_layout)],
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
