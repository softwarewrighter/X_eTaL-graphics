//! The lights' buffers and bind group: set, updated for a camera each
//! frame, bound before lit things draw; and their shadow maps.

use bytemuck::Zeroable;
use glam::{Mat4, Vec3};
use graphics_camera::CameraUniforms;
use graphics_cascades::{faces, sun_cascades};
use graphics_clusters::{CLUSTERS, PointLight, assign};
use graphics_metrics::FrameCounters;

use crate::around::{AMBIENT, Surroundings};
use crate::buffers::{buffer, group, write};
use crate::frame::{Frame, Light, frame, lights};
use crate::maps::{MOST_CASTERS, SUN_SIZE, ShadowMaps};

/// Toward the sun, as lib/shade.wgsl and the sky have it.
pub const SUN: [f32; 3] = [0.4, 0.8, 0.6];

pub struct Lights {
    list: Vec<PointLight>,
    /// How strong the sun is with these lights (1 full, 0 out).
    pub sun: f32,
    /// How strong the light from all around is: a white light's, or
    /// with an environment (`environment`), how much of its light.
    pub ambient: f32,
    /// What casts shadows, and the maps they are drawn into.
    pub maps: ShadowMaps,
    /// The environment things are lit from, if any.
    pub(crate) around: Surroundings,
    frame: wgpu::Buffer,
    lights: wgpu::Buffer,
    ranges: wgpu::Buffer,
    indices: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Lights {
    /// No lights and no shadows (a lit shader adds nothing).
    pub fn new(device: &wgpu::Device) -> Self {
        let storage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let frame = buffer(
            device,
            bytemuck::bytes_of(&Frame::zeroed()),
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let lights = buffer(device, bytemuck::bytes_of(&Light::zeroed()), storage);
        let ranges = buffer(device, &vec![0u8; CLUSTERS * 8], storage);
        let indices = buffer(device, &[0u8; 4], storage);
        let maps = ShadowMaps::new(device, false, 0);
        let around = Surroundings::none(device);
        let group = group(
            device,
            [&frame, &lights, &ranges, &indices],
            (&maps, &around),
        );
        Lights {
            list: Vec::new(),
            sun: 1.0,
            ambient: AMBIENT,
            maps,
            around,
            frame,
            lights,
            ranges,
            indices,
            group,
        }
    }

    /// The lights from now on (their buffer grown if they need it).
    pub fn set(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: Vec<PointLight>,
    ) -> u64 {
        let gpu = lights(&list);
        self.list = list;
        let bytes: &[u8] = bytemuck::cast_slice(&gpu);
        if write((device, queue), &mut self.lights, bytes) {
            self.regroup(device);
        }
        bytes.len() as u64
    }

    /// How many lights there are.
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// Whether the sun casts shadows, and how many of the lights do (the
    /// first ones; at most MOST_CASTERS): new maps for them.
    pub fn shadows(&mut self, device: &wgpu::Device, sun: bool, casters: usize) {
        self.maps = ShadowMaps::new(device, sun, casters.min(MOST_CASTERS));
        self.regroup(device);
    }

    /// Make and send the clusters' lists and the shadows' matrices for
    /// `camera` (before the passes); nothing with no lights, no shadows
    /// and the sun and the light from all around as they are unless set.
    pub fn update(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera: &CameraUniforms,
    ) -> FrameCounters {
        let plain = self.sun == 1.0 && self.ambient == AMBIENT && !self.around.lit;
        if self.list.is_empty() && !self.maps.sun && plain {
            return FrameCounters::default();
        }
        let model = Mat4::from_cols_array_2d(&camera.model);
        let vp = Mat4::from_cols_array_2d(&camera.mvp) * model.inverse();
        let sun = self
            .maps
            .sun
            .then(|| sun_cascades(vp, Vec3::from(SUN), SUN_SIZE));
        let casters = self.maps.casters.min(self.list.len());
        let faces: Vec<Mat4> = self.list[..casters]
            .iter()
            .flat_map(|l| faces(Vec3::from(l.position), l.radius))
            .collect();
        let around = (self.ambient, self.around.lit);
        let frame = frame(
            (self.list.len(), vp),
            (self.sun, sun.as_ref()),
            (casters, around),
        );
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        let mut sent = size_of::<Frame>() as u64 + self.maps.write(queue, sun.as_ref(), &faces);
        if !self.list.is_empty() {
            let clustered = assign(&self.list, vp);
            queue.write_buffer(&self.ranges, 0, bytemuck::cast_slice(&clustered.ranges));
            let numbers: &[u8] = bytemuck::cast_slice(&clustered.indices);
            if write((device, queue), &mut self.indices, numbers) {
                self.regroup(device);
            }
            sent += (CLUSTERS * 8 + numbers.len()) as u64;
        }
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: sent,
        }
    }

    /// Bind them as group 1 of an open pass.
    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(1, &self.group, &[]);
    }

    pub(crate) fn regroup(&mut self, device: &wgpu::Device) {
        let buffers = [&self.frame, &self.lights, &self.ranges, &self.indices];
        self.group = group(device, buffers, (&self.maps, &self.around));
    }
}
