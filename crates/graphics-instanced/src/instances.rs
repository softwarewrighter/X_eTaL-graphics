//! Instances: a lit mesh's buffers (shared), an instance buffer of
//! rows, the camera uniforms and the materials' bind groups.

use graphics_arrays::{Rows, row_bytes, rows_at};
use graphics_math::{CameraUniforms, Surface};
use graphics_metrics::FrameCounters;
use graphics_scenes::{Filter, LitMesh, Materials};
use wgpu::util::DeviceExt;

use crate::pipeline::{pipelines, row_buffer};
use crate::place::center;

pub struct Instances {
    /// Opaque, then blended (for a translucent surface).
    pipelines: [wgpu::RenderPipeline; 2],
    vertices: wgpu::Buffer,
    indices: (wgpu::Buffer, wgpu::IndexFormat),
    index_count: u32,
    rows: wgpu::Buffer,
    /// Whether rows are full transforms (graphics-arrays' Rows::Full).
    full: bool,
    /// Rows the buffer holds (at least 1).
    capacity: usize,
    count: usize,
    uniforms: wgpu::Buffer,
    /// How every instance answers the light (its glow times each row's
    /// color): at first the mesh's.
    pub surface: Surface,
    /// Where translucent sets are sorted from: the mean of the rows'
    /// places, plus the mesh's center (kept when a write covers every row).
    pub center: [f32; 3],
    mesh_center: [f32; 3],
    /// One bind group a filter: nearest, linear.
    bind_groups: [wgpu::BindGroup; 2],
}

impl Instances {
    /// `rows` instances of `mesh` for `format` targets, textured from
    /// `materials`; the set keeps the rows' layout.
    pub fn new(
        (device, queue, format): (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        mesh: &LitMesh,
        materials: &Materials,
        rows: &Rows,
    ) -> Self {
        let (vertices, indices, index_count) = mesh.geometry();
        let full = matches!(rows, Rows::Full(_));
        // a buffer may not be empty: room for one unused row when none
        let capacity = rows.len().max(1);
        let buffer = row_buffer(device, capacity, full);
        queue.write_buffer(&buffer, 0, rows.bytes());
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("instances camera"),
            contents: bytemuck::bytes_of(&CameraUniforms::cube(0.0, 1.0)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let (pipelines, layout) = pipelines(device, format, full);
        let maps = Some(mesh.maps.as_deref().unwrap_or(materials.plain()));
        let bind_groups = [Filter::Nearest, Filter::Linear]
            .map(|f| materials.bind(device, &layout, (&uniforms, maps), f));
        Instances {
            pipelines,
            vertices,
            indices,
            index_count,
            rows: buffer,
            full,
            capacity,
            count: rows.len(),
            uniforms,
            surface: mesh.surface,
            center: center(rows, mesh.center),
            mesh_center: mesh.center,
            bind_groups,
        }
    }

    /// How many instances there are, and whether their rows are full
    /// transforms.
    pub fn count(&self) -> (usize, bool) {
        (self.count, self.full)
    }

    /// Make the set `count` rows long. Rows kept are as they were; new
    /// ones are unset until written, and when the buffer grows (to at
    /// least twice) none are kept. Whether it grew.
    pub fn resize(&mut self, device: &wgpu::Device, count: usize) -> bool {
        let grow = count > self.capacity;
        if grow {
            self.capacity = count.max(2 * self.capacity);
            self.rows = row_buffer(device, self.capacity, self.full);
        }
        self.count = count;
        grow
    }

    /// Rewrite `rows` from row `first` (from 0) in place; the bytes
    /// written, or why the rows do not fit.
    pub fn set(&mut self, queue: &wgpu::Queue, first: i64, rows: &Rows) -> Result<u64, String> {
        if matches!(rows, Rows::Full(_)) != self.full {
            return Err(format!(
                "instance rows: this set's rows are {} Floats",
                row_bytes(self.full) / 4
            ));
        }
        let at = rows_at(first, rows.len(), self.count)?;
        let bytes = rows.bytes();
        let offset = (at * row_bytes(self.full)) as wgpu::BufferAddress;
        queue.write_buffer(&self.rows, offset, bytes);
        if at == 0 && rows.len() == self.count {
            self.center = center(rows, self.mesh_center);
        }
        Ok(bytes.len() as u64)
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

    /// What it gives the shadow passes: nothing when it has no rows or
    /// is translucent (light passes through).
    pub fn caster(&self) -> Option<graphics_lights::Caster<'_>> {
        (self.count > 0 && !self.surface.translucent()).then(|| graphics_lights::Caster {
            group: &self.bind_groups[0],
            vertices: &self.vertices,
            indices: (&self.indices.0, self.indices.1),
            index_count: self.index_count,
            rows: Some((&self.rows, self.full, self.count as u32)),
        })
    }

    /// Record every instance, one draw, into an open pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        if self.count == 0 {
            return FrameCounters::default();
        }
        pass.set_pipeline(&self.pipelines[usize::from(self.surface.translucent())]);
        pass.set_bind_group(
            0,
            &self.bind_groups[(filter == Filter::Linear) as usize],
            &[],
        );
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.rows.slice(..));
        pass.set_index_buffer(self.indices.0.slice(..), self.indices.1);
        pass.draw_indexed(0..self.index_count, 0, 0..self.count as u32);
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 0,
        }
    }
}
