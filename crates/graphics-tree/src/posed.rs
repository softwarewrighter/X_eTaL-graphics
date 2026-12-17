//! A pose kept whole: every node's world transform (what skinning reads)
//! beside the rows drawn from them.

use glam::Mat4;
use graphics_arrays::{TRANSFORM_FLOATS, TransformRow, transforms};

use crate::Tree;
use crate::pose::{matrix, row};

/// A tree at a pose: a world transform and a row a node.
#[derive(Clone, Debug, PartialEq)]
pub struct Posed {
    /// Every node's world transform, hidden or not.
    pub world: Vec<Mat4>,
    /// The rows to draw (a hidden node's quaternion 0 0 0 0).
    pub rows: Vec<TransformRow>,
}

impl Tree {
    /// The tree at a pose: `values` are the joints' angles (one a joint)
    /// or a node's local row each (TRANSFORM_FLOATS a node).
    pub fn posed(&self, values: &[f64]) -> Result<Posed, String> {
        let n = self.len();
        let (locals, rows) = if values.len() == self.joints() && !self.joints.is_empty() {
            (self.angled(values)?, self.rest.clone())
        } else if values.len() == TRANSFORM_FLOATS * n {
            let rows = transforms(values).map_err(|e| format!("tree pose {e}"))?;
            (rows.iter().map(matrix).collect(), rows)
        } else {
            return Err(format!(
                "tree pose: {} Floats for {n} nodes: an angle a joint ({}) or a row a node ({})",
                values.len(),
                self.joints(),
                TRANSFORM_FLOATS * n
            ));
        };
        let world = self.world(&locals);
        let rows = world.iter().zip(&rows).map(|(m, r)| row(m, r)).collect();
        Ok(Posed { world, rows })
    }
}
