//! Full-transform instance rows: x y z, a quaternion, three scales,
//! r g b; whole rows of finite numbers, scales 0 or more, colors 0 to
//! 1; and a set's rows in either layout.

use graphics_arrays::{Rows, TRANSFORM_FLOATS, row_bytes, transforms};

const ROW: [f64; 13] = [
    1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 3.0, 0.5, 0.5, 0.5,
];

#[test]
fn rows_of_thirteen_floats_become_transforms() {
    assert_eq!(TRANSFORM_FLOATS, 13);
    assert_eq!(transforms(&ROW).unwrap(), [ROW.map(|f| f as f32)]);
    assert!(transforms(&[]).unwrap().is_empty());
    // a quaternion need not be unit length, and 0 0 0 0 (hidden) is allowed
    let mut hidden = ROW;
    hidden[3..7].copy_from_slice(&[0.0; 4]);
    assert!(transforms(&hidden).is_ok());
}

#[test]
fn bad_transform_rows_are_refused_with_a_message() {
    assert_eq!(
        transforms(&ROW[..8]).unwrap_err(),
        "transforms: 8 Floats is not a whole number of rows (13 a row: x y z, qx qy qz qw, sx sy sz, r g b)"
    );
    let mut bad = ROW;
    bad[8] = -1.0;
    assert_eq!(
        transforms(&bad).unwrap_err(),
        "transform row 0: scales 1 -1 3 must each be 0 or more"
    );
    let mut bad = ROW;
    bad[12] = 2.0;
    assert_eq!(
        transforms(&bad).unwrap_err(),
        "transform row 0: color 0.5 0.5 2 must each be from 0 to 1"
    );
    let mut bad = ROW;
    bad[4] = f64::INFINITY;
    assert_eq!(
        transforms(&bad).unwrap_err(),
        "transform row 0: every value must be a finite number"
    );
}

#[test]
fn a_sets_rows_are_read_in_its_own_layout() {
    let eight = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let yaw = Rows::parse(&eight, false).unwrap();
    assert_eq!((yaw.len(), yaw.bytes().len()), (1, 32));
    let full = Rows::parse(&ROW, true).unwrap();
    assert_eq!((full.len(), full.bytes().len()), (1, 52));
    assert!(Rows::parse(&eight, true).is_err());
    assert!(Rows::parse(&ROW, false).is_err());
    assert_eq!((row_bytes(false), row_bytes(true)), (32, 52));
}
