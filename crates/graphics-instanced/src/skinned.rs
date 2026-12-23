//! A rig's skinned meshes (try-3D-modelling-engines' ask T4): each drawn as a set of
//! one row from the vertices its skinning pass writes, posed by the
//! values that pose the rig's nodes (the joints' world transforms times
//! their inverse binds), so a rigid rig and a skinned one animate alike.
//! A skinned mesh is not placed by its node: the row only carries the
//! node's color, and hides the mesh when the node is hidden.

use graphics_arrays::{Rows, TransformRow};
use graphics_math::Vertex;
use graphics_scenes::{LitMesh, Materials};
use graphics_skin::{Influence, Skin};
use graphics_skinning::Skinning;
use graphics_tree::Posed;

use crate::{Instances, Rig};

/// A skinned mesh ready for a rig: drawn from its pass's vertices.
pub struct SkinnedMesh {
    node: usize,
    skin: usize,
    mesh: LitMesh,
    pass: Skinning,
}

impl SkinnedMesh {
    /// `mesh`, uploaded from `rest` vertices weighted by `influences`,
    /// skinned by skin `skin` (of `joints` joints) at node `node` (from 0).
    pub fn new(
        device: &wgpu::Device,
        mut mesh: LitMesh,
        (rest, influences): (&[Vertex], &[Influence]),
        (node, skin, joints): (usize, usize, usize),
    ) -> Result<SkinnedMesh, String> {
        let pass = Skinning::new(device, (rest, influences), joints)?;
        mesh.vertices = pass.posed.clone();
        Ok(SkinnedMesh {
            node,
            skin,
            mesh,
            pass,
        })
    }
}

impl Rig {
    /// The rig with `skins` and the `meshes` they move, posed at rest.
    pub fn with_skins(
        mut self,
        gpu: (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        (skins, meshes): (Vec<Skin>, Vec<SkinnedMesh>),
        materials: &Materials,
    ) -> Result<Rig, String> {
        let n = self.tree.len();
        for m in meshes {
            if m.node >= n || m.skin >= skins.len() {
                return Err(format!(
                    "skinned mesh: node {} of {n}, skin {} of {}",
                    m.node + 1,
                    m.skin + 1,
                    skins.len()
                ));
            }
            let rows = Rows::Full(vec![[0.0; 13]]);
            self.sets
                .push(Instances::new(gpu, &m.mesh, materials, &rows));
            let set = self.sets.len() - 1;
            self.skinned.push((m.node, m.skin, set, m.pass));
        }
        self.skins = skins;
        let rest = self.tree.posed(&self.tree.rest_rows())?;
        self.pose_skins(gpu.1, &rest)?;
        Ok(self)
    }

    /// Skin every skinned mesh at `posed` and write its row; the bytes
    /// written.
    pub(crate) fn pose_skins(&mut self, queue: &wgpu::Queue, posed: &Posed) -> Result<u64, String> {
        let mut bytes = 0;
        for (node, skin, set, pass) in &self.skinned {
            let matrices = self.skins[*skin].matrices(&posed.world)?;
            bytes += pass.pose(queue, &matrices)?;
            let rows = Rows::Full(vec![row(&posed.rows[*node])]);
            bytes += self.sets[*set].set(queue, 0, &rows)?;
        }
        Ok(bytes)
    }
}

/// A skinned mesh's row: in place (its skin places it), with its node's
/// color, hidden when the node is.
fn row(node: &TransformRow) -> TransformRow {
    let hidden = node[3..7].iter().all(|&f| f == 0.0);
    let w = if hidden { 0.0 } else { 1.0 };
    [
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, w, 1.0, 1.0, 1.0, node[10], node[11], node[12],
    ]
}
