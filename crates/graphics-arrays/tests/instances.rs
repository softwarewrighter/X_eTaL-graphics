//! Instance rows: x y z, yaw, scale, r g b; whole rows of finite
//! numbers, scale 0 or more, colors 0 to 1; and which rows a partial
//! update may write.

use graphics_arrays::{INSTANCE_FLOATS, instances, rows_at};

#[test]
fn rows_of_eight_floats_become_instances() {
    let rows = instances(&[
        1.0, 2.0, 3.0, 90.0, 0.5, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ])
    .unwrap();
    assert_eq!(INSTANCE_FLOATS, 8);
    assert_eq!(rows, [[1.0, 2.0, 3.0, 90.0, 0.5, 1.0, 0.5, 0.0], [0.0; 8]]);
    assert_eq!(instances(&[]).unwrap(), Vec::<[f32; 8]>::new());
}

#[test]
fn bad_rows_are_refused_with_a_message() {
    assert_eq!(
        instances(&[0.0; 9]).unwrap_err(),
        "instances: 9 Floats is not a whole number of rows (8 a row: x y z yaw scale r g b)"
    );
    let mut row = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    row[0] = f64::NAN;
    assert_eq!(
        instances(&row).unwrap_err(),
        "instance row 0: every value must be a finite number"
    );
    let row = [
        0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 1.0, 1.0, 1.0,
    ];
    assert_eq!(
        instances(&row).unwrap_err(),
        "instance row 1: scale -1 must be 0 (hidden) or more"
    );
    let row = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.5, 1.0];
    assert_eq!(
        instances(&row).unwrap_err(),
        "instance row 0: color 1 1.5 1 must each be from 0 to 1"
    );
}

#[test]
fn a_partial_update_must_fall_within_the_rows() {
    assert_eq!(rows_at(0, 10, 10), Ok(0));
    assert_eq!(rows_at(4, 6, 10), Ok(4));
    assert_eq!(rows_at(10, 0, 10), Ok(10));
    assert_eq!(
        rows_at(5, 6, 10).unwrap_err(),
        "instance rows 5 to 10: there are 10 (rows 0 to 9)"
    );
    assert_eq!(
        rows_at(-1, 1, 10).unwrap_err(),
        "instance rows -1 to -1: there are 10 (rows 0 to 9)"
    );
}
