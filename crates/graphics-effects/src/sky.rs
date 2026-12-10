//! The sky behind everything: its colors from the zenith to the
//! horizon to the ground, and the sun where the lit shaders' sun is.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use graphics_camera::CameraUniforms;
use graphics_metrics::FrameCounters;

use crate::pipe::{Meets, pipeline, uniform, world_to_clip};

const SHADER: &str = include_str!("../../../shaders/wgsl/sky.wgsl");
/// Where the sun is: lib/shade.wgsl's SUN.
const SUN: Vec3 = Vec3::new(0.4, 0.8, 0.6);
/// The cosine of the sun's radius (about 1.3 degrees).
const SUN_SIZE: f32 = 0.99975;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    inverse: [[f32; 4]; 4],
    eye: [f32; 4],
    colors: [[f32; 4]; 3],
    sun: [f32; 4],
}

pub struct Sky {
    /// Linear r g b at the zenith, the horizon and the ground.
    pub colors: [[f32; 3]; 3],
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Sky {
    /// The colors from 9 Floats (zenith, horizon, ground: r g b each,
    /// linear, not negative).
    pub fn colors(row: &[f64]) -> Result<[[f32; 3]; 3], String> {
        if row.len() != 9 {
            return Err(format!(
                "sky: {} Floats, where it takes 9 (zenith, horizon, ground: r g b each)",
                row.len()
            ));
        }
        if row.iter().any(|c| c.is_nan() || *c < 0.0) {
            return Err("sky: its colors must not be negative".to_string());
        }
        let c = |k: usize| [0, 1, 2].map(|i| row[3 * k + i] as f32);
        Ok([c(0), c(1), c(2)])
    }

    pub fn new(
        (device, format): (&wgpu::Device, wgpu::TextureFormat),
        colors: [[f32; 3]; 3],
    ) -> Sky {
        let meets = Meets {
            depth: false,
            add: false,
        };
        let pipeline = pipeline((device, format), ("sky.wgsl", SHADER), &[], meets);
        let (uniforms, group) = uniform(device, &pipeline, bytemuck::bytes_of(&Uniforms::zeroed()));
        Sky {
            colors,
            pipeline,
            uniforms,
            group,
        }
    }

    /// Send what `camera` sees of it (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        let sun = SUN.normalize();
        let u = Uniforms {
            inverse: world_to_clip(camera).inverse().to_cols_array_2d(),
            eye: camera.eye,
            colors: self.colors.map(|[r, g, b]| [r, g, b, 1.0]),
            sun: [sun.x, sun.y, sun.z, SUN_SIZE],
        };
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&u));
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: size_of::<Uniforms>() as u64,
        }
    }

    /// Draw it over the whole view, behind everything drawn after.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> FrameCounters {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}
