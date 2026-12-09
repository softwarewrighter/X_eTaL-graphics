//! A node tree drawn (try-forma's ask T2): a lit mesh a node (or none,
//! for a node that only carries others), its nodes posed each frame by
//! local rows or joint angles and composed here; drawn as one set of
//! full-transform instances a distinct mesh, so a frame is a draw a
//! mesh however many nodes share it.

use graphics_arrays::{Rows, TransformRow};
use graphics_metrics::FrameCounters;
use graphics_scenes::{Filter, LitMesh, Materials};
use graphics_tree::Tree;

use crate::Instances;

pub struct Rig {
    tree: Tree,
    /// A set a distinct mesh, in the order the meshes first appear.
    pub sets: Vec<Instances>,
    /// Each node's set and row in it, if it has a mesh.
    slots: Vec<Option<(usize, usize)>>,
}

impl Rig {
    /// `tree` drawn with `meshes`, one a node (None: no mesh), each
    /// named by a key two nodes share when they share the mesh; at rest.
    pub fn new(
        gpu: (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        tree: Tree,
        meshes: &[Option<(i64, &LitMesh)>],
        materials: &Materials,
    ) -> Rig {
        let mut keys: Vec<(i64, &LitMesh, usize)> = Vec::new();
        let slots: Vec<Option<(usize, usize)>> = meshes
            .iter()
            .map(|m| {
                let (key, mesh) = (*m)?;
                let set = match keys.iter().position(|k| k.0 == key) {
                    Some(set) => set,
                    None => {
                        keys.push((key, mesh, 0));
                        keys.len() - 1
                    }
                };
                keys[set].2 += 1;
                Some((set, keys[set].2 - 1))
            })
            .collect();
        let rest = split(&tree.at_rest(), &slots, keys.len());
        let sets = keys
            .iter()
            .zip(rest)
            .map(|((_, mesh, _), rows)| Instances::new(gpu, mesh, materials, &Rows::Full(rows)))
            .collect();
        Rig { tree, sets, slots }
    }

    /// The tree drawn: its nodes, names and rest rows.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// How many nodes, and how many joints a pose by angles takes.
    pub fn count(&self) -> (usize, usize) {
        (self.tree.len(), self.tree.joints())
    }

    /// Pose the tree (graphics-tree's Tree::pose: an angle a joint or a
    /// row a node) and rewrite every set's rows; the bytes written.
    pub fn pose(&self, queue: &wgpu::Queue, values: &[f64]) -> Result<u64, String> {
        let rows = self.tree.pose(values)?;
        let mut bytes = 0;
        for (set, rows) in self
            .sets
            .iter()
            .zip(split(&rows, &self.slots, self.sets.len()))
        {
            bytes += set.set(queue, 0, &Rows::Full(rows))?;
        }
        Ok(bytes)
    }

    /// Record every set, a draw a set with rows, into an open pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        self.sets
            .iter()
            .map(|s| s.draw(pass, filter))
            .fold(FrameCounters::default(), |a, b| FrameCounters {
                draw_calls: a.draw_calls + b.draw_calls,
                bytes_uploaded: a.bytes_uploaded + b.bytes_uploaded,
            })
    }
}

/// Each node's row into its set, in slot order.
fn split(
    rows: &[TransformRow],
    slots: &[Option<(usize, usize)>],
    sets: usize,
) -> Vec<Vec<TransformRow>> {
    let mut out = vec![Vec::new(); sets];
    for (row, slot) in rows.iter().zip(slots) {
        if let Some((set, _)) = slot {
            out[*set].push(*row);
        }
    }
    out
}
