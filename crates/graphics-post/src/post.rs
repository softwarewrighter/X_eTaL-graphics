//! The post passes' pipelines and uniforms, built once for the color
//! format frames are finished into, and finishing a frame.

use std::cell::Cell;

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use graphics_camera::CameraUniforms;
use graphics_metrics::FrameCounters;
use wgpu::util::DeviceExt;

use crate::HDR;
use crate::attachments::Attachments;
use crate::passes::{bloom, pass};
use crate::pipes::{BLOOM, COMPOSITE, OCCLUDED, OCCLUSION, pipeline, sampler};
use crate::settings::{Finish, Settings};

/// occlusion.wgsl's Occlusion.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Occlusion {
    world_to_clip: [[f32; 4]; 4],
    clip_to_world: [[f32; 4]; 4],
    eye: [f32; 4],
}

pub struct Post {
    pub(crate) occlusion: wgpu::RenderPipeline,
    pub(crate) down: wgpu::RenderPipeline,
    pub(crate) up: wgpu::RenderPipeline,
    pub(crate) composite: wgpu::RenderPipeline,
    pub(crate) sampler: wgpu::Sampler,
    pub(crate) occlusion_uniforms: wgpu::Buffer,
    pub(crate) finish_uniforms: wgpu::Buffer,
    /// What `finish_uniforms` holds (sent again only when it changes).
    sent: Cell<Finish>,
}

impl Post {
    /// The passes for frames finished into targets of `format`.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Post {
        let uniform = |bytes: &[u8]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("post"),
                contents: bytes,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        };
        Post {
            occlusion: pipeline(device, ("occlusion", OCCLUSION, "fs_main"), OCCLUDED, false),
            down: pipeline(device, ("bloom down", BLOOM, "fs_down"), HDR, false),
            up: pipeline(device, ("bloom up", BLOOM, "fs_up"), HDR, true),
            composite: pipeline(device, ("composite", COMPOSITE, "fs_main"), format, false),
            sampler: sampler(device),
            occlusion_uniforms: uniform(bytemuck::bytes_of(&Occlusion::zeroed())),
            finish_uniforms: uniform(bytemuck::bytes_of(&Finish::new(None, 1))),
            sent: Cell::new(Finish::new(None, 1)),
        }
    }

    /// The frame drawn into `drawn` finished into `target` by `settings`
    /// (None: copied as it is), its ambient occlusion seen by `camera`
    /// (none without one); the passes it took (the copy of an unfinished
    /// frame not counted, as a resolve is not) and the bytes sent.
    pub fn finish(
        &self,
        (queue, encoder): (&wgpu::Queue, &mut wgpu::CommandEncoder),
        (drawn, target): (&Attachments, &wgpu::TextureView),
        (settings, camera): (Option<Settings>, Option<&CameraUniforms>),
    ) -> FrameCounters {
        let mut passes = 0;
        let mut sent = 0;
        let occluding = settings.filter(|s| s.occlusion > 0.0).and(camera);
        let mut used = settings;
        match occluding {
            Some(camera) => {
                queue.write_buffer(
                    &self.occlusion_uniforms,
                    0,
                    bytemuck::bytes_of(&seen(camera)),
                );
                sent += size_of::<Occlusion>() as u64;
                pass(
                    encoder,
                    &drawn.occluded,
                    (&self.occlusion, &drawn.occlusion),
                );
                passes += 1;
            }
            None => {
                used = used.map(|s| Settings {
                    occlusion: 0.0,
                    ..s
                });
            }
        }
        if settings.is_some_and(|s| s.bloom > 0.0) {
            passes += bloom(self, encoder, drawn);
        }
        let finish = Finish::new(used, drawn.levels.len());
        if finish != self.sent.get() {
            queue.write_buffer(&self.finish_uniforms, 0, bytemuck::bytes_of(&finish));
            self.sent.set(finish);
            sent += size_of::<Finish>() as u64;
        }
        pass(encoder, target, (&self.composite, &drawn.composite));
        FrameCounters {
            draw_calls: passes + u32::from(settings.is_some()),
            bytes_uploaded: sent,
        }
    }
}

/// What occlusion.wgsl needs of `camera`.
fn seen(camera: &CameraUniforms) -> Occlusion {
    let model = Mat4::from_cols_array_2d(&camera.model);
    let world_to_clip = Mat4::from_cols_array_2d(&camera.mvp) * model.inverse();
    Occlusion {
        world_to_clip: world_to_clip.to_cols_array_2d(),
        clip_to_world: world_to_clip.inverse().to_cols_array_2d(),
        eye: camera.eye,
    }
}
