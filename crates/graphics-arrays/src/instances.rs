//! Instances: one row each, x y z (where), yaw (degrees, turning the
//! mesh's front, -z, toward +x, as the camera turns), scale (0 hides
//! it), r g b (multiplying the mesh's colors).

/// Floats an instance row: x y z yaw scale r g b.
pub const INSTANCE_FLOATS: usize = 8;

/// An instance row as the GPU takes it.
pub type InstanceRow = [f32; INSTANCE_FLOATS];

/// Instance rows, a whole number of INSTANCE_FLOATS (none is allowed).
pub fn instances(floats: &[f64]) -> Result<Vec<InstanceRow>, String> {
    if !floats.len().is_multiple_of(INSTANCE_FLOATS) {
        return Err(format!(
            "instances: {} Floats is not a whole number of rows ({INSTANCE_FLOATS} a row: x y z yaw scale r g b)",
            floats.len()
        ));
    }
    floats
        .as_chunks::<INSTANCE_FLOATS>()
        .0
        .iter()
        .enumerate()
        .map(|(n, row)| check(n, row).map(|()| row.map(|f| f as f32)))
        .collect()
}

fn check(n: usize, row: &[f64; INSTANCE_FLOATS]) -> Result<(), String> {
    if row.iter().any(|f| !f.is_finite()) {
        return Err(format!(
            "instance row {n}: every value must be a finite number"
        ));
    }
    if row[4] < 0.0 {
        return Err(format!(
            "instance row {n}: scale {} must be 0 (hidden) or more",
            row[4]
        ));
    }
    if row[5..].iter().any(|c| !(0.0..=1.0).contains(c)) {
        return Err(format!(
            "instance row {n}: color {} {} {} must each be from 0 to 1",
            row[5], row[6], row[7]
        ));
    }
    Ok(())
}

/// Where `rows` rows written from row `first` (from 0) start, if they
/// fall within `count` rows.
pub fn rows_at(first: i64, rows: usize, count: usize) -> Result<usize, String> {
    let fits = usize::try_from(first)
        .ok()
        .filter(|&f| f.checked_add(rows).is_some_and(|end| end <= count));
    fits.ok_or_else(|| {
        format!(
            "instance rows {first} to {}: there are {count} (rows 0 to {})",
            first + rows as i64 - 1,
            count as i64 - 1
        )
    })
}
