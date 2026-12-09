//! Posing a tree: local transforms (a full-transform row a node), or
//! joint angles (a node's rest transform, then its joint's motion),
//! composed parent first into world transforms, and given back as the
//! rows an instance set draws. A row whose quaternion is 0 0 0 0 hides
//! its node; its children are carried as if it were not turned.

use glam::{Mat4, Quat, Vec3};
use graphics_arrays::{TRANSFORM_FLOATS, TransformRow, transforms};

use crate::Tree;

impl Tree {
    /// Every node's local transform at joint `angles` (degrees, one a
    /// node with a joint, in node order): its rest transform, then its
    /// joint's motion.
    pub fn angled(&self, angles: &[f64]) -> Result<Vec<Mat4>, String> {
        let n = self.joints();
        if n == 0 {
            return Err(
                "tree pose: the tree has no joints, so it is posed by rows (13 Floats a node)"
                    .to_string(),
            );
        }
        if angles.len() != n || angles.iter().any(|a| !a.is_finite()) {
            return Err(format!(
                "tree pose: {} angles for {n} joints (one finite number a joint, degrees)",
                angles.len()
            ));
        }
        let mut next = angles.iter();
        Ok(self
            .rest
            .iter()
            .zip(&self.joints)
            .map(|(rest, joint)| match joint.turns() {
                true => matrix(rest) * joint.motion(*next.next().unwrap_or(&0.0) as f32),
                false => matrix(rest),
            })
            .collect())
    }

    /// The rest rows as given (local, a row a node), one array: the
    /// rows a pose by rows starts from.
    pub fn rest_rows(&self) -> Vec<f64> {
        self.rest.iter().flatten().map(|&f| f64::from(f)).collect()
    }

    /// The rows to draw at rest: the rest transforms composed.
    pub fn at_rest(&self) -> Vec<TransformRow> {
        let locals: Vec<Mat4> = self.rest.iter().map(matrix).collect();
        let world = self.world(&locals);
        world
            .iter()
            .zip(&self.rest)
            .map(|(m, r)| row(m, r))
            .collect()
    }

    /// World transforms from `locals`, a node's under its parent's.
    pub fn world(&self, locals: &[Mat4]) -> Vec<Mat4> {
        let mut world: Vec<Mat4> = Vec::with_capacity(locals.len());
        for (k, local) in locals.iter().enumerate() {
            let parent = self.parents[k].map_or(Mat4::IDENTITY, |p| world[p]);
            world.push(parent * *local);
        }
        world
    }

    /// The rows to draw at a pose: `values` are the joints' angles (one
    /// a joint) or a node's local row each (TRANSFORM_FLOATS a node). Colors and hiding come from the local rows, or from the
    /// rest rows when posed by angles.
    pub fn pose(&self, values: &[f64]) -> Result<Vec<TransformRow>, String> {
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
        Ok(world.iter().zip(&rows).map(|(m, r)| row(m, r)).collect())
    }
}

/// A row's transform: scaled, turned (a zero quaternion as none), moved.
fn matrix(r: &TransformRow) -> Mat4 {
    let q = Quat::from_xyzw(r[3], r[4], r[5], r[6]);
    let turn = if q.length() > 0.0 {
        q.normalize()
    } else {
        Quat::IDENTITY
    };
    let scale = Vec3::new(r[7], r[8], r[9]);
    Mat4::from_scale_rotation_translation(scale, turn, Vec3::new(r[0], r[1], r[2]))
}

/// A world transform as a row, with `local`'s color, hidden if it was.
fn row(m: &Mat4, local: &TransformRow) -> TransformRow {
    let (s, q, t) = m.to_scale_rotation_translation();
    let hidden = local[3..7].iter().all(|&f| f == 0.0);
    let q = if hidden { [0.0; 4] } else { q.to_array() };
    [
        t.x, t.y, t.z, q[0], q[1], q[2], q[3], s.x, s.y, s.z, local[10], local[11], local[12],
    ]
}
