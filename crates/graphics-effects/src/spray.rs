//! A spray on the GPU: an emitter's particles at the spray's time,
//! sent each frame and drawn as spots facing the eye, added to what is
//! behind.

use std::cell::Cell;

use bytemuck::{Pod, Zeroable};
use graphics_camera::CameraUniforms;
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

use crate::pipe::{Meets, pipeline, uniform, world_to_clip};
use crate::{Emitter, particles};

const SHADER: &str = include_str!("../../../shaders/wgsl/particles.wgsl");

/// A particle as particles.wgsl reads it: x y z size, r g b alpha.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spot {
    place: [f32; 4],
    color: [f32; 4],
}

pub struct Spray {
    pub emitter: Emitter,
    /// Seconds since it started.
    pub time: f64,
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// Room for the most it has alive at once.
    spots: wgpu::Buffer,
    /// How many the last update sent.
    sent: Cell<u32>,
}

impl Spray {
    pub fn new((device, format): (&wgpu::Device, wgpu::TextureFormat), emitter: Emitter) -> Spray {
        let rows = wgpu::VertexBufferLayout {
            array_stride: size_of::<Spot>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
        };
        let meets = Meets {
            depth: true,
            add: true,
        };
        let pipeline = pipeline(
            (device, format),
            ("particles.wgsl", SHADER),
            &[Some(rows)],
            meets,
        );
        let camera = CameraUniforms::cube(0.0, 1.0);
        let (uniforms, group) = uniform(device, &pipeline, bytemuck::bytes_of(&camera));
        let spots = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("spray"),
            contents: &vec![0u8; emitter.most() * size_of::<Spot>()],
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        Spray {
            emitter,
            time: 0.0,
            pipeline,
            uniforms,
            group,
            spots,
            sent: Cell::new(0),
        }
    }

    /// Send its particles at its time, seen by `camera` (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        let mut seen = *camera;
        seen.mvp = world_to_clip(camera).to_cols_array_2d();
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&seen));
        let spots: Vec<Spot> = particles(&self.emitter, self.time)
            .iter()
            .map(|p| Spot {
                place: [p.position[0], p.position[1], p.position[2], p.size],
                color: p.color,
            })
            .collect();
        if !spots.is_empty() {
            queue.write_buffer(&self.spots, 0, bytemuck::cast_slice(&spots));
        }
        self.sent.set(spots.len() as u32);
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: (size_of::<CameraUniforms>() + size_of_val(spots.as_slice())) as u64,
        }
    }

    /// Draw what the last update sent.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> FrameCounters {
        let n = self.sent.get();
        if n == 0 {
            return FrameCounters::default();
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.spots.slice(..));
        pass.draw(0..6, 0..n);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}
