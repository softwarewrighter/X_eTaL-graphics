//! Which lights each cluster lists: a light's reach, bounded by the box
//! around its sphere, as tiles and slices.

use glam::{Mat4, Vec3};

use crate::grid::{SLICES, TILES_X, TILES_Y, index, slice_of, tile_of};
use crate::{CLUSTERS, PointLight};

/// The lists: for each cluster where its lights start in `indices` and
/// how many there are; the lights by number, in order within a list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clustered {
    pub ranges: Vec<[u32; 2]>,
    pub indices: Vec<u32>,
}

/// The tiles (x, then y) and slices a light can reach, seen through
/// `vp` (world to clip, clip w the depth in front); None if it reaches
/// nothing seen.
fn reach(light: &PointLight, vp: Mat4) -> Option<[[usize; 2]; 3]> {
    let c = Vec3::from_array(light.position);
    let r = light.radius;
    let depth = (vp * c.extend(1.0)).w;
    if depth + r <= 0.0 {
        return None;
    }
    let slices = [slice_of(depth - r), slice_of(depth + r)];
    let mut lo = [1.0f32, 1.0];
    let mut hi = [-1.0f32, -1.0];
    for k in 0..8 {
        let corner = c + r * Vec3::new(
            [-1.0, 1.0][k & 1],
            [-1.0, 1.0][k >> 1 & 1],
            [-1.0, 1.0][k >> 2],
        );
        let clip = vp * corner.extend(1.0);
        if clip.w <= 1e-3 {
            // the box reaches behind the eye: every tile
            return Some([[0, TILES_X - 1], [0, TILES_Y - 1], slices]);
        }
        for a in 0..2 {
            lo[a] = lo[a].min(clip[a] / clip.w);
            hi[a] = hi[a].max(clip[a] / clip.w);
        }
    }
    if hi[0] < -1.0 || lo[0] > 1.0 || hi[1] < -1.0 || lo[1] > 1.0 {
        return None;
    }
    let tiles = |a: usize, n: usize| [tile_of(lo[a], n), tile_of(hi[a], n)];
    Some([tiles(0, TILES_X), tiles(1, TILES_Y), slices])
}

/// The lists for `lights` seen through `vp` (world to clip).
pub fn assign(lights: &[PointLight], vp: Mat4) -> Clustered {
    let mut lists: Vec<Vec<u32>> = vec![Vec::new(); CLUSTERS];
    for (k, light) in lights.iter().enumerate() {
        let Some([xs, ys, ss]) = reach(light, vp) else {
            continue;
        };
        for s in ss[0]..=ss[1].min(SLICES - 1) {
            for y in ys[0]..=ys[1] {
                for x in xs[0]..=xs[1] {
                    lists[index(x, y, s)].push(k as u32);
                }
            }
        }
    }
    let mut out = Clustered {
        ranges: Vec::with_capacity(CLUSTERS),
        indices: Vec::new(),
    };
    for list in lists {
        out.ranges
            .push([out.indices.len() as u32, list.len() as u32]);
        out.indices.extend(list);
    }
    out
}
