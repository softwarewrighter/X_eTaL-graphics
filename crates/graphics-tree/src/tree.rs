//! A tree's shape, made once: each node's parent (counted from 1, 0 for
//! none; a parent comes before its children), its rest transform as a
//! full-transform row (graphics-arrays' TRANSFORM_FLOATS: x y z, a
//! quaternion, three scales, r g b), and optionally a joint a node.

use graphics_arrays::{TRANSFORM_FLOATS, TransformRow, transforms};

use crate::JOINT_FLOATS;
use crate::joint::Joint;

#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    pub(crate) parents: Vec<Option<usize>>,
    pub(crate) rest: Vec<TransformRow>,
    pub(crate) joints: Vec<Joint>,
    /// A name a node (empty: none), or none at all.
    pub(crate) names: Vec<String>,
}

impl Tree {
    /// The tree of `parents.len()` nodes, checked: parents, a rest row a
    /// node, and joints (none, or one a node).
    pub fn new(parents: &[i64], rest: &[f64], joints: &[f64]) -> Result<Tree, String> {
        let n = parents.len();
        if n == 0 {
            return Err("tree: no nodes (a parent a node, 0 for none)".to_string());
        }
        let parents = parents
            .iter()
            .enumerate()
            .map(|(k, &p)| match usize::try_from(p) {
                Ok(0) => Ok(None),
                Ok(p) if p <= k => Ok(Some(p - 1)),
                _ => Err(format!(
                    "tree node {}: parent {p} must be 0 (none) or an earlier node (1 to {k})",
                    k + 1
                )),
            })
            .collect::<Result<Vec<_>, String>>()?;
        let rest = transforms(rest).map_err(|e| format!("tree rest {e}"))?;
        if rest.len() != n {
            return Err(format!(
                "tree: {} rest rows for {n} nodes (one a node)",
                rest.len()
            ));
        }
        let joints = Joint::parse(joints, n)?;
        Ok(Tree {
            parents,
            rest,
            joints,
            names: Vec::new(),
        })
    }

    /// How many nodes.
    pub fn len(&self) -> usize {
        self.parents.len()
    }

    /// Whether there are none (a tree always has at least one).
    pub fn is_empty(&self) -> bool {
        self.parents.is_empty()
    }

    /// The tree with its nodes named, one a node (an empty name is none).
    pub fn with_names<S: AsRef<str>>(mut self, names: &[S]) -> Result<Tree, String> {
        if names.len() != self.len() {
            return Err(format!(
                "tree: {} names for {} nodes (one a node)",
                names.len(),
                self.len()
            ));
        }
        self.names = names.iter().map(|n| n.as_ref().to_string()).collect();
        Ok(self)
    }

    /// The first node (from 0, in tree order) named `name`, if any.
    pub fn node(&self, name: &str) -> Option<usize> {
        match name {
            "" => None,
            _ => self.names.iter().position(|n| n == name),
        }
    }

    /// How many nodes have a joint (an axis not 0 0 0): the angles a
    /// pose by angles takes, in node order.
    pub fn joints(&self) -> usize {
        self.joints.iter().filter(|j| j.turns()).count()
    }
}

/// A tree's rows for `n` nodes as one array, split into rest rows and
/// joints: TRANSFORM_FLOATS a node (no joints), or TRANSFORM_FLOATS +
/// JOINT_FLOATS a node (a rest row, then a joint), as X_eTaL sends them.
pub fn split_rows(n: usize, floats: &[f64]) -> Result<(Vec<f64>, Vec<f64>), String> {
    let jointed = TRANSFORM_FLOATS + JOINT_FLOATS;
    if n > 0 && floats.len() == TRANSFORM_FLOATS * n {
        return Ok((floats.to_vec(), Vec::new()));
    }
    if n == 0 || floats.len() != jointed * n {
        return Err(format!(
            "tree rows: {} Floats for {n} nodes: {TRANSFORM_FLOATS} a node (x y z, qx qy qz qw, sx sy sz, r g b) or {jointed} (then a joint: axis x y z, pivot x y z, rest angle)",
            floats.len()
        ));
    }
    let (mut rest, mut joints) = (Vec::new(), Vec::new());
    for row in floats.chunks(jointed) {
        rest.extend(&row[..TRANSFORM_FLOATS]);
        joints.extend(&row[TRANSFORM_FLOATS..]);
    }
    Ok((rest, joints))
}
