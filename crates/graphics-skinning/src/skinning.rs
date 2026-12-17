//! A skinned mesh's pass: its rest vertices and influences uploaded
//! once, its joint matrices each pose, its posed vertices written by a
//! compute dispatch into a buffer that is also a vertex buffer.

use glam::Mat4;
use graphics_math::Vertex;
use graphics_skin::Influence;
use wgpu::util::DeviceExt;

const SHADER: &str = include_str!("../../../shaders/wgsl/skin.wgsl");
/// Vertices a workgroup (skin.wgsl's workgroup_size).
const GROUP: u32 = 64;

pub struct Skinning {
    device: wgpu::Device,
    pipeline: wgpu::ComputePipeline,
    group: wgpu::BindGroup,
    joints: wgpu::Buffer,
    count: usize,
    vertices: u32,
    /// The posed vertices: what the mesh is drawn from.
    pub posed: wgpu::Buffer,
}

impl Skinning {
    /// The pass for `rest` vertices weighted by `influences` (one a
    /// vertex) to a skin of `joints`; the posed buffer starts at rest.
    pub fn new(
        device: &wgpu::Device,
        (rest, influences): (&[Vertex], &[Influence]),
        joints: usize,
    ) -> Result<Skinning, String> {
        check(device, rest.len(), influences.len(), joints)?;
        let [rest_buffer, weights, joint_buffer, posed] =
            buffers(device, (rest, influences), joints);
        let pipeline = pipeline(device);
        let entries: Vec<wgpu::BindGroupEntry> = [&rest_buffer, &weights, &joint_buffer, &posed]
            .iter()
            .enumerate()
            .map(|(k, b)| wgpu::BindGroupEntry {
                binding: k as u32,
                resource: b.as_entire_binding(),
            })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skin"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        });
        Ok(Skinning {
            device: device.clone(),
            pipeline,
            group,
            joints: joint_buffer,
            count: joints,
            vertices: rest.len() as u32,
            posed,
        })
    }

    /// Pose the mesh by its joints' `matrices` (graphics-skin's
    /// Skin::matrices): written and dispatched now, ahead of any frame
    /// drawn after. The bytes written.
    pub fn pose(&self, queue: &wgpu::Queue, matrices: &[Mat4]) -> Result<u64, String> {
        if matrices.len() != self.count {
            return Err(format!(
                "skinning: {} joint matrices for a skin of {}",
                matrices.len(),
                self.count
            ));
        }
        let bytes = bytemuck::cast_slice(matrices);
        queue.write_buffer(&self.joints, 0, bytes);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.dispatch_workgroups(self.vertices.div_ceil(GROUP), 1, 1);
        }
        queue.submit([encoder.finish()]);
        Ok(bytes.len() as u64)
    }
}

/// The pass's buffers: rest vertices, influences, joint matrices (at
/// first the identity), posed vertices (at first at rest; also drawn
/// from).
fn buffers(
    device: &wgpu::Device,
    (rest, influences): (&[Vertex], &[Influence]),
    joints: usize,
) -> [wgpu::Buffer; 4] {
    let storage = wgpu::BufferUsages::STORAGE;
    let buffer = |label: &str, contents: &[u8], usage| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents,
            usage,
        })
    };
    let bytes = bytemuck::cast_slice(rest);
    let identity = vec![Mat4::IDENTITY; joints];
    [
        buffer("skin rest", bytes, storage),
        buffer("skin weights", bytemuck::cast_slice(influences), storage),
        buffer(
            "skin joints",
            bytemuck::cast_slice(&identity),
            storage | wgpu::BufferUsages::COPY_DST,
        ),
        buffer(
            "skin posed",
            bytes,
            storage | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_SRC,
        ),
    ]
}

/// skin.wgsl's compute pipeline, its layout from the shader.
fn pipeline(device: &wgpu::Device) -> wgpu::ComputePipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("skin.wgsl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("skin"),
        layout: None,
        module: &module,
        entry_point: Some("cs_main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// Whether the device can skin this mesh: compute shaders with four
/// storage buffers, a vertex at least, an influence a vertex, a joint.
fn check(
    device: &wgpu::Device,
    vertices: usize,
    influences: usize,
    joints: usize,
) -> Result<(), String> {
    let limits = device.limits();
    if limits.max_compute_invocations_per_workgroup < GROUP
        || limits.max_storage_buffers_per_shader_stage < 4
    {
        return Err("skinning needs compute shaders with 4 storage buffers, which this adapter does not have".into());
    }
    if vertices == 0 || influences != vertices || joints == 0 {
        return Err(format!(
            "skinning: {vertices} vertices, {influences} influences (one a vertex) and {joints} joints (one or more)"
        ));
    }
    Ok(())
}
