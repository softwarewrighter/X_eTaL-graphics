//! A joint: a hinge about a fixed axis through a fixed pivot, both in
//! its node's frame at rest, and the angle the node's part was built at.
//! An angle turns the part by (angle - rest) degrees, right-handed about
//! the axis. An axis of 0 0 0 is no joint: the node does not turn.

use glam::{Mat4, Quat, Vec3};

/// Floats a joint: axis x y z, pivot x y z, rest angle (degrees).
pub const JOINT_FLOATS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Joint {
    axis: Vec3,
    pivot: Vec3,
    rest: f32,
}

impl Joint {
    /// The joints of `n` nodes from `floats` (none, or JOINT_FLOATS a
    /// node), checked.
    pub(crate) fn parse(floats: &[f64], n: usize) -> Result<Vec<Joint>, String> {
        if floats.is_empty() {
            return Ok(Vec::new());
        }
        if floats.len() != JOINT_FLOATS * n || floats.iter().any(|f| !f.is_finite()) {
            return Err(format!(
                "tree joints: {} Floats, where {n} nodes take {} finite numbers (axis x y z, pivot x y z, rest angle a node) or none",
                floats.len(),
                JOINT_FLOATS * n
            ));
        }
        let v = |c: &[f64]| Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
        Ok(floats
            .chunks(JOINT_FLOATS)
            .map(|c| Joint {
                axis: v(&c[0..3]).normalize_or_zero(),
                pivot: v(&c[3..6]),
                rest: c[6] as f32,
            })
            .collect())
    }

    /// Whether this is a joint at all (an axis of 0 0 0 is none).
    pub(crate) fn turns(&self) -> bool {
        self.axis != Vec3::ZERO
    }

    /// The motion of the joint at `angle` degrees: about the axis
    /// through the pivot, by angle - rest.
    pub(crate) fn motion(&self, angle: f32) -> Mat4 {
        if !self.turns() {
            return Mat4::IDENTITY;
        }
        let turn = Quat::from_axis_angle(self.axis, (angle - self.rest).to_radians());
        Mat4::from_translation(self.pivot)
            * Mat4::from_quat(turn)
            * Mat4::from_translation(-self.pivot)
    }
}
