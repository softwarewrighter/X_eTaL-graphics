//! Instance rows with a full transform: x y z (where), a rotation as a
//! quaternion x y z w (normalized when drawn; 0 0 0 0 hides the
//! instance), a scale along each of the mesh's axes, r g b (multiplying
//! the mesh's colors). Scaled, then turned, then moved, as glTF's
//! nodes are. And a set's rows in either layout.

use crate::{INSTANCE_FLOATS, InstanceRow, instances};

/// Floats a full-transform row: x y z, qx qy qz qw, sx sy sz, r g b.
pub const TRANSFORM_FLOATS: usize = 13;

/// A full-transform row as the GPU takes it.
pub type TransformRow = [f32; TRANSFORM_FLOATS];

/// Full-transform rows, a whole number of TRANSFORM_FLOATS (none is
/// allowed).
pub fn transforms(floats: &[f64]) -> Result<Vec<TransformRow>, String> {
    if !floats.len().is_multiple_of(TRANSFORM_FLOATS) {
        return Err(format!(
            "transforms: {} Floats is not a whole number of rows ({TRANSFORM_FLOATS} a row: x y z, qx qy qz qw, sx sy sz, r g b)",
            floats.len()
        ));
    }
    floats
        .as_chunks::<TRANSFORM_FLOATS>()
        .0
        .iter()
        .enumerate()
        .map(|(n, row)| check(n, row).map(|()| row.map(|f| f as f32)))
        .collect()
}

fn check(n: usize, row: &[f64; TRANSFORM_FLOATS]) -> Result<(), String> {
    if row.iter().any(|f| !f.is_finite()) {
        return Err(format!(
            "transform row {n}: every value must be a finite number"
        ));
    }
    if row[7..10].iter().any(|&s| s < 0.0) {
        return Err(format!(
            "transform row {n}: scales {} {} {} must each be 0 or more",
            row[7], row[8], row[9]
        ));
    }
    if row[10..].iter().any(|c| !(0.0..=1.0).contains(c)) {
        return Err(format!(
            "transform row {n}: color {} {} {} must each be from 0 to 1",
            row[10], row[11], row[12]
        ));
    }
    Ok(())
}

/// A set's rows: turned about the vertical only (INSTANCE_FLOATS a
/// row) or fully (TRANSFORM_FLOATS). A set keeps the layout it was made
/// with.
#[derive(Clone, Debug, PartialEq)]
pub enum Rows {
    Yaw(Vec<InstanceRow>),
    Full(Vec<TransformRow>),
}

impl Rows {
    /// `floats` checked as rows of the layout `full` names.
    pub fn parse(floats: &[f64], full: bool) -> Result<Rows, String> {
        Ok(if full {
            Rows::Full(transforms(floats)?)
        } else {
            Rows::Yaw(instances(floats)?)
        })
    }

    /// How many rows.
    pub fn len(&self) -> usize {
        match self {
            Rows::Yaw(r) => r.len(),
            Rows::Full(r) => r.len(),
        }
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The rows as bytes, for an instance buffer.
    pub fn bytes(&self) -> &[u8] {
        match self {
            Rows::Yaw(r) => bytemuck::cast_slice(r),
            Rows::Full(r) => bytemuck::cast_slice(r),
        }
    }
}

/// Bytes a row of the layout `full` names.
pub fn row_bytes(full: bool) -> usize {
    4 * if full {
        TRANSFORM_FLOATS
    } else {
        INSTANCE_FLOATS
    }
}
