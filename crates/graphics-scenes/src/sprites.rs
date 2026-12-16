//! Sprites drawn in one instanced call: a quad an instance, facing the
//! camera about the vertical axis, cut out by alpha (sprite.wgsl).

use bytemuck::{Pod, Zeroable};
use graphics_math::{CameraUniforms, Sprite};
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

use crate::{Filter, Materials, SPRITE_KINDS, depth_state, sprite_image, sprite_size};

const SHADER: &str = include_str!("../../../shaders/wgsl/sprite.wgsl");
const ART_SIDE: u32 = 64;

/// One sprite as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Instance {
    position: [f32; 3],
    size: [f32; 2],
    layer: u32,
}

pub struct Sprites {
    pipeline: wgpu::RenderPipeline,
    instances: wgpu::Buffer,
    /// How many instances the buffer holds (at least 1).
    capacity: usize,
    count: u32,
    uniforms: wgpu::Buffer,
    /// One bind group a filter: nearest, linear.
    bind_groups: [wgpu::BindGroup; 2],
}

impl Sprites {
    /// Upload `sprites` and the sprite art for `format` targets.
    pub fn new(
        (device, queue, format): (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        sprites: &[Sprite],
    ) -> Self {
        let capacity = sprites.len().max(1);
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("sprite camera"),
            contents: bytemuck::bytes_of(&CameraUniforms::cube(0.0, 1.0)),
            usage,
        });
        let art = SPRITE_KINDS.map(|k| sprite_image(k, ART_SIDE));
        let art = Materials::from_layers((device, queue), "sprite art", &art);
        let pipeline = pipeline(device, format);
        let layout = pipeline.get_bind_group_layout(0);
        let bind_groups = [Filter::Nearest, Filter::Linear]
            .map(|f| art.bind(device, &layout, (&uniforms, None), f));
        let mut made = Sprites {
            pipeline,
            instances: instance_buffer(device, capacity),
            capacity,
            count: 0,
            uniforms,
            bind_groups,
        };
        made.set((device, queue), sprites);
        made
    }

    /// Move to `sprites`, written in place: the pipeline, the art and
    /// the instance buffer are kept, unless more sprites arrive than
    /// the buffer holds; then it grows to at least twice. Whether it
    /// grew.
    pub fn set(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        sprites: &[Sprite],
    ) -> bool {
        let grow = sprites.len() > self.capacity;
        if grow {
            self.capacity = sprites.len().max(2 * self.capacity);
            self.instances = instance_buffer(device, self.capacity);
        }
        let instances: Vec<Instance> = sprites.iter().map(instance).collect();
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&instances));
        self.count = instances.len() as u32;
        grow
    }

    /// Upload the camera (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(camera));
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: size_of::<CameraUniforms>() as u64,
        }
    }

    /// Record every sprite, one instanced draw, into an open pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        if self.count == 0 {
            return FrameCounters::default();
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(
            0,
            &self.bind_groups[(filter == Filter::Linear) as usize],
            &[],
        );
        pass.set_vertex_buffer(0, self.instances.slice(..));
        pass.draw(0..6, 0..self.count);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}

fn instance(s: &Sprite) -> Instance {
    Instance {
        position: s.position.to_array(),
        size: sprite_size(s.kind).into(),
        layer: s.kind as u32,
    }
}

/// An instance buffer for `capacity` sprites, written later.
fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sprites"),
        size: (capacity * size_of::<Instance>()) as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("sprite.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let layout = wgpu::VertexBufferLayout {
        array_stride: size_of::<Instance>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Uint32],
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sprites"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(layout)],
        },
        primitive: wgpu::PrimitiveState::default(),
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
