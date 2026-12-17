//! A skin: its joints, nodes of a tree (from 0), each with the inverse
//! bind matrix that takes the mesh from where it was bound into that
//! joint's frame. At a pose a joint's matrix is its world transform
//! times its inverse bind: where the joint has taken the skin.

use glam::Mat4;

use crate::Influence;

#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    /// Each joint's node, from 0.
    pub joints: Vec<usize>,
    pub inverse_binds: Vec<Mat4>,
}

impl Skin {
    /// The skin of `joints` (one or more), an inverse bind matrix each.
    pub fn new(joints: Vec<usize>, inverse_binds: Vec<Mat4>) -> Result<Skin, String> {
        if joints.is_empty() || joints.len() != inverse_binds.len() {
            return Err(format!(
                "skin: {} joints but {} inverse bind matrices (one a joint)",
                joints.len(),
                inverse_binds.len()
            ));
        }
        Ok(Skin {
            joints,
            inverse_binds,
        })
    }

    /// The joint matrices at a pose: every node's `world` transform.
    pub fn matrices(&self, world: &[Mat4]) -> Result<Vec<Mat4>, String> {
        self.joints
            .iter()
            .zip(&self.inverse_binds)
            .enumerate()
            .map(|(k, (&node, bind))| match world.get(node) {
                Some(w) => Ok(*w * *bind),
                None => Err(format!(
                    "skin: joint {} is node {} of a tree of {}",
                    k + 1,
                    node + 1,
                    world.len()
                )),
            })
            .collect()
    }

    /// Whether every weighted joint of `influences` is one of the skin's.
    pub fn check(&self, influences: &[Influence]) -> Result<(), String> {
        let n = self.joints.len();
        for (k, i) in influences.iter().enumerate() {
            let past = (0..4).find(|&j| i.weights[j] > 0.0 && i.joints[j] as usize >= n);
            if let Some(j) = past {
                return Err(format!(
                    "vertex {} is weighted to joint {} of a skin of {n}",
                    k + 1,
                    i.joints[j] + 1
                ));
            }
        }
        Ok(())
    }
}
