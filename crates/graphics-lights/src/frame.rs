//! What lights.wgsl reads: the frame (the view the clusters were made
//! for, counts, the sun and its shadows) and a light.

use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use graphics_cascades::{CASCADES, Sun};
use graphics_clusters::{PointLight, SLICES, TILES_X, TILES_Y, Z_FAR, Z_NEAR};

use crate::around::AMBIENT;
use crate::maps::{POINT_SIZE, SUN_SIZE};

/// How far a point is moved along its normal before its shadow is
/// looked up, in texels of the map (against shadow acne).
const NORMAL_OFFSET: f32 = 1.5;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Frame {
    view_projection: [[f32; 4]; 4],
    /// lights, tiles across, tiles up, slices
    count: [u32; 4],
    /// the nearest slice's depth, slices per natural log of depth, how
    /// much the sun is dimmed (0 not at all, 1 out), how much the light
    /// from all around is (AMBIENT less it: 0 unless set)
    depth: [f32; 4],
    /// each cascade's matrix
    cascades: [[[f32; 4]; 4]; CASCADES],
    /// the view depth each cascade ends at; how wide a cascade's texel
    /// is, as a share of the cascade
    splits: [f32; 4],
    /// whether the sun casts shadows (1), how many lights do (the first),
    /// whether things are lit from an environment (1)
    shadow: [u32; 4],
    /// a point map's texel (share of a face); the normal offset in texels
    bias: [f32; 4],
}

/// One light as lights.wgsl reads it: x y z radius, r g b 0.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Light {
    place: [f32; 4],
    color: [f32; 4],
}

pub(crate) fn lights(list: &[PointLight]) -> Vec<Light> {
    list.iter()
        .map(|l| Light {
            place: [l.position[0], l.position[1], l.position[2], l.radius],
            color: [l.color[0], l.color[1], l.color[2], 0.0],
        })
        .collect()
}

/// The frame for `count` lights seen through `vp`, the sun at
/// `sun_strength`, its cascades if it casts shadows, `casters`, and
/// the light from all around (its strength; from an environment).
pub(crate) fn frame(
    (count, vp): (usize, Mat4),
    (sun_strength, sun): (f32, Option<&Sun>),
    (casters, (ambient, around)): (usize, (f32, bool)),
) -> Frame {
    let cascades = sun.map_or([Mat4::ZERO; CASCADES], |s| s.matrices);
    let splits = sun.map_or([0.0; CASCADES], |s| s.splits);
    Frame {
        view_projection: vp.to_cols_array_2d(),
        count: [count as u32, TILES_X as u32, TILES_Y as u32, SLICES as u32],
        depth: [
            Z_NEAR,
            SLICES as f32 / (Z_FAR / Z_NEAR).ln(),
            1.0 - sun_strength,
            AMBIENT - ambient,
        ],
        cascades: cascades.map(|m| m.to_cols_array_2d()),
        splits: [splits[0], splits[1], splits[2], 1.0 / SUN_SIZE as f32],
        shadow: [
            u32::from(sun.is_some()),
            casters as u32,
            u32::from(around),
            0,
        ],
        bias: [1.0 / POINT_SIZE as f32, NORMAL_OFFSET, 0.0, 0.0],
    }
}
