//! Sets of instances: a lit mesh drawn at many places in one draw, a
//! row each (graphics-arrays' INSTANCE_FLOATS: x y z, yaw, scale, r g
//! b), changed in place and in part.

use graphics_instanced::Instances;
use graphics_wgpu::FORMAT;

use crate::graphics::{Mesh, text};
use crate::{Graphics, arrays};

impl Graphics {
    /// Instances of the lit mesh `mesh`, a row each (none is allowed).
    pub fn instances_create(&mut self, mesh: i64, rows: &[f64]) -> Result<i64, String> {
        let Mesh::Lit(lit) = self.meshes.get(mesh).map_err(text)? else {
            return Err(format!("mesh {mesh} is flat: instances need a lit mesh"));
        };
        let rows = arrays::instances(rows)?;
        let gpu = (&self.gpu.device, &self.gpu.queue, FORMAT);
        let made = Instances::new(gpu, lit, &self.materials, &rows);
        self.instances.insert(made).map_err(text)
    }

    /// Rewrite the rows of `id` from row `first` (from 0) in place; the
    /// bytes count in the next frame's metrics.
    pub fn instances_set(&mut self, id: i64, first: i64, rows: &[f64]) -> Result<(), String> {
        let set = self.instances.get(id).map_err(text)?;
        let rows = arrays::instances(rows)?;
        self.pending += set.set(&self.gpu.queue, first, &rows)?;
        Ok(())
    }
}
