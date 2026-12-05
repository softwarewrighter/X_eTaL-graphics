//! The instancing demo's field (demos/03-instancing.xtl computes the
//! same in X_eTaL): n cubes on a square grid FIELD_GAP apart, as many
//! a row as the square root of n, bobbing and turning with time and
//! colored by place, as instance rows.

use std::ops::Range;

use crate::InstanceRow;

/// Meters between neighboring cubes.
pub const FIELD_GAP: f32 = 1.5;

/// Cubes a row, and the last row's number, for n cubes.
fn shape(n: usize) -> (usize, usize) {
    let side = ((n as f64).sqrt().floor() as usize).max(1);
    (side, n.saturating_sub(1) / side)
}

/// Rows `which` of a field of `n` cubes at `t` seconds: each bobbing
/// (half a meter, a wave across the field) and turning 90 degrees a
/// second; red grows along a row, green down the columns.
pub fn field(n: usize, t: f64, which: Range<usize>) -> Vec<InstanceRow> {
    let (side, last) = shape(n);
    let gap = f64::from(FIELD_GAP);
    which
        .map(|i| {
            let (col, row) = ((i % side) as f64, (i / side) as f64);
            let x = gap * (col - (side as f64 - 1.0) / 2.0);
            let z = gap * (row - last as f64 / 2.0);
            let y = 0.6 + 0.5 * (2.0 * t + 0.35 * (col + row)).sin();
            let yaw = (37 * i % 360) as f64 + 90.0 * t;
            let red = col / (side as f64 - 1.0).max(1.0);
            let green = row / (last as f64).max(1.0);
            [x, y, z, yaw, 0.8, red, green, 0.6].map(|f| f as f32)
        })
        .collect()
}

/// An eye (x y z yaw pitch) that sees a field of `n` cubes whole.
pub fn field_eye(n: usize) -> [f32; 5] {
    let (side, last) = shape(n);
    let half = FIELD_GAP * (side - 1).max(last) as f32 / 2.0;
    [0.0, 1.0 + 1.0 * half, 2.0 + 1.6 * half, 0.0, -32.0]
}

/// The fog density (per meter; 0 is none) a field of `n` cubes is seen
/// through from field_eye(n). Up to 1,000 cubes none: they stand
/// pixels apart. Beyond, cubes far off stand about a pixel apart and
/// shimmer, so they fade into the background: the density is 0.8 over
/// the eye's distance to the field's center, the same look at any size.
pub fn field_fog(n: usize) -> f32 {
    if n <= 1000 {
        return 0.0;
    }
    let [_, y, z, ..] = field_eye(n);
    0.8 / (y - 0.6).hypot(z)
}
