//! Instances: a lit mesh's buffers (shared), an instance buffer of
//! rows, the camera uniforms and the materials' bind groups.

use graphics_arrays::{InstanceRow, rows_at};
use graphics_math::CameraUniforms;
use graphics_metrics::FrameCounters;
use graphics_scenes::{Filter, LitMesh, Materials};
use wgpu::util::DeviceExt;

use crate::pipeline::pipeline;

pub struct Instances {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    rows: wgpu::Buffer,
    count: usize,
    uniforms: wgpu::Buffer,
    /// One bind group a filter: nearest, linear.
    bind_groups: [wgpu::BindGroup; 2],
}

impl Instances {
    /// `rows` instances of `mesh` for `format` targets, textured from
    /// `materials`.
    pub fn new(
        (device, queue, format): (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        mesh: &LitMesh,
        materials: &Materials,
        rows: &[InstanceRow],
    ) -> Self {
        let (vertices, indices, index_count) = mesh.geometry();
        // a buffer may not be empty: room for one unused row when none
        let size = size_of::<InstanceRow>() * rows.len().max(1);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instances"),
            size: size as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&buffer, 0, bytemuck::cast_slice(rows));
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("instances camera"),
            contents: bytemuck::bytes_of(&CameraUniforms::cube(0.0, 1.0)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let pipeline = pipeline(device, format);
        let layout = pipeline.get_bind_group_layout(0);
        let bind_groups = [Filter::Nearest, Filter::Linear]
            .map(|f| materials.bind(device, &layout, &uniforms, f));
        Instances {
            pipeline,
            vertices,
            indices,
            index_count,
            rows: buffer,
            count: rows.len(),
            uniforms,
            bind_groups,
        }
    }

    /// How many instances there are.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Rewrite `rows` from row `first` (from 0) in place; the bytes
    /// written, or why the rows do not fit.
    pub fn set(
        &self,
        queue: &wgpu::Queue,
        first: i64,
        rows: &[InstanceRow],
    ) -> Result<u64, String> {
        let at = rows_at(first, rows.len(), self.count)?;
        let bytes: &[u8] = bytemuck::cast_slice(rows);
        let offset = (at * size_of::<InstanceRow>()) as wgpu::BufferAddress;
        queue.write_buffer(&self.rows, offset, bytes);
        Ok(bytes.len() as u64)
    }

    /// Upload the camera (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(camera));
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: size_of::<CameraUniforms>() as u64,
        }
    }

    /// Record every instance, one draw, into an open pass.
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
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.rows.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..self.index_count, 0, 0..self.count as u32);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}
