//! Where a set is: the mean of its rows' places.

use graphics_arrays::Rows;

/// The mean of `rows`' places (x y z, the first three Floats of either
/// layout), moved by the mesh's own center `mesh`.
pub(crate) fn center(rows: &Rows, mesh: [f32; 3]) -> [f32; 3] {
    let places: Vec<[f32; 3]> = match rows {
        Rows::Yaw(r) => r.iter().map(|r| [r[0], r[1], r[2]]).collect(),
        Rows::Full(r) => r.iter().map(|r| [r[0], r[1], r[2]]).collect(),
    };
    let n = places.len().max(1) as f32;
    let sum = places
        .iter()
        .fold([0.0; 3], |a, p| [0, 1, 2].map(|i| a[i] + p[i]));
    [0, 1, 2].map(|i| sum[i] / n + mesh[i])
}
