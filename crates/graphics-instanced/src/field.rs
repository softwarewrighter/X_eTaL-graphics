//! The instancing scene: graphics-arrays' field of cubes, its rows
//! written each frame (all of them, or a tenth), seen from the eye
//! that sees it whole.

use std::ops::Range;

use glam::Vec3;
use graphics_arrays::{Rows, field, field_eye, field_fog};
use graphics_math::FirstPerson;
use graphics_metrics::FrameCounters;
use graphics_scenes::{FieldParams, Filter, LitMesh, Materials};

use crate::Instances;

pub struct Field {
    instances: Instances,
    /// The fog's color (the background's), for large fields.
    fog: [f32; 3],
}

impl Field {
    /// An empty field of `cube`s for `format` targets, fading into
    /// `fog` (a color) when large.
    pub fn new(
        gpu: (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        (cube, materials): (&LitMesh, &Materials),
        fog: [f32; 3],
    ) -> Self {
        Field {
            instances: Instances::new(gpu, cube, materials, &Rows::Yaw(Vec::new())),
            fog,
        }
    }

    /// Move the field to `f` (every row when the count changed) and
    /// upload the camera (before the pass).
    pub fn update(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        f: FieldParams,
        aspect: f32,
    ) -> FrameCounters {
        let n = f.count;
        let changed = self.instances.count().0 != n;
        if changed {
            self.instances.resize(device, n);
        }
        let which = match (changed, f.tenth) {
            (false, Some(k)) => tenth(n, k),
            _ => 0..n,
        };
        let rows = Rows::Yaw(field(n, f.time, which.clone()));
        // the rows are within the field by construction
        let written = self.instances.set(queue, which.start as i64, &rows);
        let [x, y, z, yaw, pitch] = field_eye(n);
        let eye = FirstPerson::new(Vec3::new(x, y, z), yaw, pitch);
        let uniforms = eye.uniforms(aspect).with_fog(self.fog, field_fog(n));
        let camera = self.instances.update(queue, &uniforms);
        FrameCounters {
            draw_calls: 0,
            bytes_uploaded: written.unwrap_or(0) + camera.bytes_uploaded,
        }
    }

    /// Record the field, one draw, into an open pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        self.instances.draw(pass, filter)
    }
}

/// Rows of the `k`th tenth (0 to 9) of `n`.
fn tenth(n: usize, k: usize) -> Range<usize> {
    let k = k.min(9);
    k * n / 10..(k + 1) * n / 10
}
