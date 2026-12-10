//! The lights' buffers and bind group: set, updated for a camera each
//! frame, bound before lit things draw.

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use graphics_camera::CameraUniforms;
use graphics_clusters::{CLUSTERS, PointLight, SLICES, TILES_X, TILES_Y, Z_FAR, Z_NEAR, assign};
use graphics_metrics::FrameCounters;

use crate::buffers::{buffer, group};

/// What lights.wgsl reads first: the view-projection the clusters were
/// made for, the light count and the grid, how slices deepen.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    view_projection: [[f32; 4]; 4],
    /// lights, tiles across, tiles up, slices
    count: [u32; 4],
    /// the nearest slice's depth, slices per natural log of depth, how
    /// much the sun is dimmed (0 not at all, 1 out)
    depth: [f32; 4],
}

/// One light as lights.wgsl reads it: x y z radius, r g b 0.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Light {
    place: [f32; 4],
    color: [f32; 4],
}

pub struct Lights {
    list: Vec<PointLight>,
    /// How strong the sun is with these lights (1 full, 0 out).
    pub sun: f32,
    frame: wgpu::Buffer,
    lights: wgpu::Buffer,
    ranges: wgpu::Buffer,
    indices: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Lights {
    /// The layout lit pipelines take as group 1: the frame (0), the
    /// lights (1), the clusters' ranges (2) and light numbers (3).
    pub fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let read = wgpu::BufferBindingType::Storage { read_only: true };
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lights"),
            entries: &[
                entry(0, wgpu::BufferBindingType::Uniform),
                entry(1, read),
                entry(2, read),
                entry(3, read),
            ],
        })
    }

    /// No lights (a lit shader adds nothing).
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
        let group = group(device, [&frame, &lights, &ranges, &indices]);
        Lights {
            list: Vec::new(),
            sun: 1.0,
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
        let gpu: Vec<Light> = list
            .iter()
            .map(|l| Light {
                place: [l.position[0], l.position[1], l.position[2], l.radius],
                color: [l.color[0], l.color[1], l.color[2], 0.0],
            })
            .collect();
        self.list = list;
        let bytes: &[u8] = bytemuck::cast_slice(&gpu);
        self.write(device, queue, bytes, Slot::Lights)
    }

    /// How many lights there are.
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// Make and send the clusters' lists for `camera` (before the pass);
    /// nothing with no lights.
    pub fn update(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera: &CameraUniforms,
    ) -> FrameCounters {
        if self.list.is_empty() {
            return FrameCounters::default();
        }
        let model = Mat4::from_cols_array_2d(&camera.model);
        let vp = Mat4::from_cols_array_2d(&camera.mvp) * model.inverse();
        let clustered = assign(&self.list, vp);
        let frame = Frame {
            view_projection: vp.to_cols_array_2d(),
            count: [
                self.list.len() as u32,
                TILES_X as u32,
                TILES_Y as u32,
                SLICES as u32,
            ],
            depth: [
                Z_NEAR,
                SLICES as f32 / (Z_FAR / Z_NEAR).ln(),
                1.0 - self.sun,
                0.0,
            ],
        };
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        queue.write_buffer(&self.ranges, 0, bytemuck::cast_slice(&clustered.ranges));
        let indices = self.write(
            device,
            queue,
            bytemuck::cast_slice(&clustered.indices),
            Slot::Indices,
        );
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: (size_of::<Frame>() + CLUSTERS * 8) as u64 + indices,
        }
    }

    /// Bind them as group 1 of an open pass.
    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(1, &self.group, &[]);
    }

    /// Write `bytes` to the lights or the light numbers, the buffer (and
    /// the bind group) remade larger when they do not fit; the bytes.
    fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        slot: Slot,
    ) -> u64 {
        let target = match slot {
            Slot::Lights => &mut self.lights,
            Slot::Indices => &mut self.indices,
        };
        if bytes.len() as u64 > target.size() {
            let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
            *target = buffer(device, &vec![0u8; bytes.len().next_power_of_two()], usage);
            self.group = group(
                device,
                [&self.frame, &self.lights, &self.ranges, &self.indices],
            );
        }
        let target = match slot {
            Slot::Lights => &self.lights,
            Slot::Indices => &self.indices,
        };
        if !bytes.is_empty() {
            queue.write_buffer(target, 0, bytes);
        }
        bytes.len() as u64
    }
}

enum Slot {
    Lights,
    Indices,
}
