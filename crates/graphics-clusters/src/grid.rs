//! The clusters: tiles across the view and slices into it, and which
//! one a point falls in (as lights.wgsl finds it).

/// Tiles across and up the view.
pub const TILES_X: usize = 16;
pub const TILES_Y: usize = 9;
/// Slices into the view, from Z_NEAR to Z_FAR meters, each a fixed
/// ratio deeper than the one before (the nearest takes everything
/// nearer, the farthest everything beyond).
pub const SLICES: usize = 24;
pub const Z_NEAR: f32 = 0.5;
pub const Z_FAR: f32 = 100.0;
/// Every cluster.
pub const CLUSTERS: usize = TILES_X * TILES_Y * SLICES;

/// The slice at `depth` meters in front of the eye.
pub fn slice_of(depth: f32) -> usize {
    let s = (depth.max(Z_NEAR) / Z_NEAR).ln() * SLICES as f32 / (Z_FAR / Z_NEAR).ln();
    (s.floor() as usize).min(SLICES - 1)
}

/// The tile at `ndc` (-1 to 1) of `tiles` across.
pub(crate) fn tile_of(ndc: f32, tiles: usize) -> usize {
    let t = ((ndc * 0.5 + 0.5) * tiles as f32).floor();
    t.clamp(0.0, tiles as f32 - 1.0) as usize
}

/// The cluster of a point at `ndc_x`, `ndc_y` (-1 to 1, y up) and
/// `depth` meters in front: (slice by row) by tile, x fastest.
pub fn cluster_of(ndc_x: f32, ndc_y: f32, depth: f32) -> usize {
    index(
        tile_of(ndc_x, TILES_X),
        tile_of(ndc_y, TILES_Y),
        slice_of(depth),
    )
}

pub(crate) fn index(x: usize, y: usize, slice: usize) -> usize {
    (slice * TILES_Y + y) * TILES_X + x
}
