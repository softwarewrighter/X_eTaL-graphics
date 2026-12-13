//! The sun's cascades: the view cut into slices by depth, each slice
//! seen by an orthographic view from the sun just large enough for it.

use glam::camera::rh::{proj::directx::orthographic, view::look_at_mat4};
use glam::{Mat4, Vec3};

/// How many cascades the sun has.
pub const CASCADES: usize = 3;
/// How far from the eye shadows of the sun are drawn (meters); beyond,
/// everything is in the sun.
pub const SHADOW_DISTANCE: f32 = 60.0;
/// How far behind a slice (toward the sun) things still cast onto it.
const BEHIND: f32 = 60.0;
/// Between even splits (0) and splits growing by a ratio (1).
const LAMBDA: f32 = 0.6;

/// The sun's cascades for one view: the view depth each ends at, and
/// the matrix that takes a world point to its place in each map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    pub splits: [f32; CASCADES],
    pub matrices: [Mat4; CASCADES],
}

/// The cascades for the view `vp` (projection times view, its depth
/// from 0 to 1) with the sun toward `toward` (from the ground up to the
/// sun), for maps `size` texels across.
pub fn sun_cascades(vp: Mat4, toward: Vec3, size: u32) -> Sun {
    let rays = rays(vp);
    let near = rays[0].depths.0;
    let far = rays[0].depths.1.min(SHADOW_DISTANCE);
    let splits: [f32; CASCADES] = std::array::from_fn(|k| {
        let f = (k + 1) as f32 / CASCADES as f32;
        let ratio = near * (far / near).powf(f);
        LAMBDA * ratio + (1.0 - LAMBDA) * (near + (far - near) * f)
    });
    let matrices = std::array::from_fn(|k| {
        let from = if k == 0 { near } else { splits[k - 1] };
        let corners: Vec<Vec3> = rays
            .iter()
            .flat_map(|r| [r.at(from), r.at(splits[k])])
            .collect();
        cascade(&corners, toward.normalize(), size)
    });
    Sun { splits, matrices }
}

/// Which cascade shades a point at view depth `depth`, if any.
pub fn cascade_of(splits: &[f32; CASCADES], depth: f32) -> Option<usize> {
    splits.iter().position(|&s| depth < s)
}

/// A corner ray of the view, from its near plane to its far plane.
struct Ray {
    near: Vec3,
    far: Vec3,
    /// the view depths at the two ends
    depths: (f32, f32),
}

impl Ray {
    /// The point on the ray at view depth `d` (depth is linear along it).
    fn at(&self, d: f32) -> Vec3 {
        let t = (d - self.depths.0) / (self.depths.1 - self.depths.0);
        self.near + (self.far - self.near) * t
    }
}

/// The four corner rays of the view.
fn rays(vp: Mat4) -> [Ray; 4] {
    let inv = vp.inverse();
    let depth = |p: Vec3| (vp * p.extend(1.0)).w;
    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(x, y)| {
        let near = inv.project_point3(Vec3::new(x, y, 0.0));
        let far = inv.project_point3(Vec3::new(x, y, 1.0));
        Ray {
            near,
            far,
            depths: (depth(near), depth(far)),
        }
    })
}

/// The orthographic view from the sun (toward `toward`, unit length)
/// over the sphere around `corners`, moved in whole texels of a map
/// `size` across so that shadow edges hold still as the view moves.
fn cascade(corners: &[Vec3], toward: Vec3, size: u32) -> Mat4 {
    let center = corners.iter().copied().sum::<Vec3>() / corners.len() as f32;
    let radius = corners
        .iter()
        .map(|c| c.distance(center))
        .fold(0.0f32, f32::max);
    let radius = (radius * 16.0).ceil() / 16.0;
    let up = if toward.y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let eye = center + toward * (radius + BEHIND);
    let view = look_at_mat4(eye, center, up);
    let proj = orthographic(-radius, radius, -radius, radius, 0.0, 2.0 * radius + BEHIND);
    let m = proj * view;
    let half = size as f32 / 2.0;
    let origin = m.project_point3(Vec3::ZERO) * half;
    let snap = (origin.round() - origin) / half;
    Mat4::from_translation(Vec3::new(snap.x, snap.y, 0.0)) * m
}
