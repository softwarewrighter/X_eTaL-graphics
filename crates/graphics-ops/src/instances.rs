//! Sets of instances: a lit mesh drawn at many places in one draw, a
//! row each (graphics-arrays' INSTANCE_FLOATS: x y z, yaw, scale, r g
//! b), changed in place and in part; and the light a lit mesh, a grid
//! or a set gives off.

use graphics_ids::Kind;
use graphics_instanced::Instances;
use graphics_wgpu::FORMAT;

use crate::graphics::{Mesh, text};
use crate::{Graphics, arrays};
use arrays::Rows;

impl Graphics {
    /// Instances of the lit mesh `mesh`, a row each (none is allowed).
    pub fn instances_create(&mut self, mesh: i64, rows: &[f64]) -> Result<i64, String> {
        self.make_instances(mesh, Rows::parse(rows, false)?)
    }

    /// Instances of the lit mesh `mesh` with full transforms, a row
    /// each (arrays::TRANSFORM_FLOATS: x y z, a quaternion x y z w,
    /// three scales, r g b; none is allowed).
    pub fn transforms_create(&mut self, mesh: i64, rows: &[f64]) -> Result<i64, String> {
        self.make_instances(mesh, Rows::parse(rows, true)?)
    }

    fn make_instances(&mut self, mesh: i64, rows: Rows) -> Result<i64, String> {
        let Mesh::Lit(lit) = self.meshes.get(mesh).map_err(text)? else {
            return Err(format!("mesh {mesh} is flat: instances need a lit mesh"));
        };
        let gpu = (&self.gpu.device, &self.gpu.queue, FORMAT);
        let made = Instances::new(gpu, lit, &self.materials, &rows);
        self.instances.insert(made).map_err(text)
    }

    /// Rewrite the rows of `id` from row `first` (from 0) in place; the
    /// bytes count in the next frame's metrics.
    pub fn instances_set(&mut self, id: i64, first: i64, rows: &[f64]) -> Result<(), String> {
        let set = self.instances.get(id).map_err(text)?;
        let rows = Rows::parse(rows, set.count().1)?;
        self.pending += set.set(&self.gpu.queue, first, &rows)?;
        Ok(())
    }

    /// Light `id` (a lit mesh, a grid or a set of instances) gives off
    /// from now on: red green blue, added after the lighting and before
    /// the fog (a set's times each row's color); 0 0 0 is none.
    pub fn glow_set(&mut self, id: i64, rgb: &[f64]) -> Result<(), String> {
        let glow = arrays::glow(rgb)?;
        let lit = match Kind::of(id) {
            Some(Kind::Mesh) => match self.meshes.get_mut(id).map_err(text)? {
                Mesh::Lit(lit) => lit,
                Mesh::Flat(_) => return Err(format!("mesh {id} is flat: only lit meshes glow")),
            },
            Some(Kind::Grid) => &mut self.grids.get_mut(id).map_err(text)?.1,
            Some(Kind::Instances) => {
                self.instances.get_mut(id).map_err(text)?.glow = glow;
                return Ok(());
            }
            _ => {
                return Err(format!(
                    "id {id} is not a lit mesh, a grid or a set of instances"
                ));
            }
        };
        lit.glow = glow;
        Ok(())
    }
}
