//! Sets of instances: a lit mesh drawn at many places in one draw, a
//! row each (graphics-arrays' INSTANCE_FLOATS: x y z, yaw, scale, r g
//! b), changed in place and in part; node trees drawn as such sets,
//! posed a frame at a time; and the light a lit mesh, a grid or a set
//! gives off.

use graphics_ids::Kind;
use graphics_instanced::{Instances, Rig};
use graphics_tree::Tree;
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

    /// A node tree drawn with `meshes` (a lit mesh id a node, 0 for a
    /// node that only carries others): `parents` (counted from 1, 0 for
    /// none, a parent before its children), `rest` (a full-transform row
    /// a node) and `joints` (none, or graphics_tree::JOINT_FLOATS a node:
    /// axis x y z, pivot x y z, rest angle; an axis of 0 0 0 is none).
    pub fn tree_create(
        &mut self,
        meshes: &[i64],
        parents: &[i64],
        rest: &[f64],
        joints: &[f64],
    ) -> Result<i64, String> {
        let tree = Tree::new(parents, rest, joints)?;
        if meshes.len() != tree.len() {
            return Err(format!(
                "tree: {} meshes for {} nodes (a lit mesh id a node, 0 for none)",
                meshes.len(),
                tree.len()
            ));
        }
        let lit = meshes
            .iter()
            .map(|&id| match id {
                0 => Ok(None),
                id => match self.meshes.get(id).map_err(text)? {
                    Mesh::Lit(lit) => Ok(Some((id, lit))),
                    Mesh::Flat(_) => Err(format!("mesh {id} is flat: a tree's meshes are lit")),
                },
            })
            .collect::<Result<Vec<_>, String>>()?;
        let gpu = (&self.gpu.device, &self.gpu.queue, FORMAT);
        let made = Rig::new(gpu, tree, &lit, &self.materials);
        self.trees.insert(made).map_err(text)
    }

    /// Pose the tree `id` for the next frame: its joints' angles
    /// (degrees, one a joint in node order) or a local row a node
    /// (TRANSFORM_FLOATS), composed parent first; the bytes count in the
    /// next frame's metrics.
    pub fn tree_pose(&mut self, id: i64, values: &[f64]) -> Result<(), String> {
        let rig = self.trees.get(id).map_err(text)?;
        self.pending += rig.pose(&self.gpu.queue, values)?;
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
