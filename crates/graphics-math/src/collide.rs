//! Moving through a grid: a body slides along walls instead of passing
//! through them.

use glam::Vec3;

use crate::{CELL, Grid};

impl Grid {
    /// Where a body of `radius` at `from` ends up moving by `delta`:
    /// x then z, each stopping at a wall (so it slides along walls);
    /// height is not limited.
    pub fn slide(&self, from: Vec3, delta: Vec3, radius: f32) -> Vec3 {
        let mut p = from;
        for axis in [0, 2] {
            let (d, mut to) = (delta[axis], p);
            to[axis] += d;
            if d != 0.0 && self.blocked(to, radius) {
                to[axis] = match d > 0.0 {
                    true => ((p[axis] + radius) / CELL).ceil() * CELL - radius,
                    false => ((p[axis] - radius) / CELL).floor() * CELL + radius,
                };
            }
            p = to;
        }
        Vec3::new(p.x, from.y + delta.y, p.z)
    }

    /// Whether a square of half-size `r` around `p` overlaps a wall.
    fn blocked(&self, p: Vec3, r: f32) -> bool {
        let span = |a: f32| ((a - r) / CELL).floor() as i32..((a + r) / CELL).ceil() as i32;
        span(p.z).any(|z| span(p.x).any(|x| self.is_wall(x, z)))
    }
}
