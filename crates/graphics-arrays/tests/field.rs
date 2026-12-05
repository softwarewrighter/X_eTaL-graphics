//! The instancing demo's field: n cubes on a square grid, bobbing and
//! turning with time, colored by place; the eye that sees it whole.

use graphics_arrays::{FIELD_GAP, field, field_eye, field_fog};

#[test]
fn a_field_has_a_row_a_cube_laid_out_on_a_square_grid() {
    let rows = field(100, 0.0, 0..100);
    assert_eq!(rows.len(), 100);
    // 10 by 10, centered: the first cube at -4.5 gaps on x and z
    let first = rows[0];
    assert_eq!([first[0], first[2]], [-4.5 * FIELD_GAP, -4.5 * FIELD_GAP]);
    let last = rows[99];
    assert_eq!([last[0], last[2]], [4.5 * FIELD_GAP, 4.5 * FIELD_GAP]);
    // scale 0.8, colors from place: red along a row, green down columns
    assert_eq!(first[4], 0.8);
    assert_eq!(&first[5..], [0.0, 0.0, 0.6]);
    assert_eq!(&last[5..], [1.0, 1.0, 0.6]);
}

#[test]
fn rows_of_a_part_are_those_rows_of_the_whole() {
    let whole = field(1000, 1.25, 0..1000);
    assert_eq!(field(1000, 1.25, 300..400), whole[300..400]);
}

#[test]
fn time_bobs_and_turns_the_cubes() {
    let (a, b) = (field(10, 0.0, 0..10), field(10, 0.5, 0..10));
    for (a, b) in a.iter().zip(&b) {
        assert_eq!([a[0], a[2]], [b[0], b[2]], "they stay in place");
        assert_ne!(a[1], b[1], "they bob");
        assert!((b[3] - a[3] - 45.0).abs() < 1e-3, "90 degrees a second");
    }
}

#[test]
fn counts_that_are_not_squares_fill_rows_of_the_square_root() {
    let rows = field(1000, 0.0, 0..1000);
    // 31 a row: 32 full rows and 8 in the last, centered on 32 rows
    assert_eq!(rows[31][2] - rows[0][2], FIELD_GAP);
    assert_eq!(rows[999][2], 16.0 * FIELD_GAP);
    assert_eq!(rows[0][2], -16.0 * FIELD_GAP);
}

#[test]
fn the_eye_backs_away_as_the_field_grows() {
    let [x, y, z, yaw, pitch] = field_eye(100);
    assert_eq!([x, yaw], [0.0, 0.0]);
    assert!(pitch < 0.0);
    let far = field_eye(100_000);
    assert!(far[1] > y && far[2] > z);
}

/// Every cube of a field of `n`, seen from field_eye(n), lies between
/// the camera's near and far planes (none clipped away by distance).
fn within_reach(n: usize) -> bool {
    let [x, y, z, yaw, pitch] = field_eye(n);
    let eye = graphics_math::FirstPerson::new(glam::Vec3::new(x, y, z), yaw, pitch);
    let mvp = glam::Mat4::from_cols_array_2d(&eye.uniforms(4.0 / 3.0).mvp);
    field(n, 0.0, 0..n).iter().all(|row| {
        let c = mvp * glam::Vec4::new(row[0], row[1], row[2], 1.0);
        c.w > 0.0 && c.z >= 0.0 && c.z <= c.w
    })
}

#[test]
fn no_field_the_demo_offers_is_past_the_far_plane() {
    for n in [100, 1000, 10_000, 100_000] {
        assert!(
            within_reach(n),
            "a field of {n} cubes reaches past the far plane"
        );
    }
}

/// How much of a cube's light reaches the eye through the field's fog:
/// exp(-density * distance), as the shaders fade it.
fn clear_at(n: usize, i: usize) -> f32 {
    let [x, y, z, ..] = field_eye(n);
    let row = field(n, 0.0, i..i + 1)[0];
    let d = glam::Vec3::new(row[0] - x, row[1] - y, row[2] - z).length();
    (-field_fog(n) * d).exp()
}

#[test]
fn small_fields_have_no_fog_and_large_ones_fade_toward_the_back() {
    assert_eq!(field_fog(100), 0.0);
    assert_eq!(field_fog(1000), 0.0);
    for n in [10_000, 100_000] {
        let side = (n as f64).sqrt() as usize;
        // a cube near the front (the middle of the last full row) keeps
        // most of its light, the farthest (a back corner) little of it
        let front = (n / side - 1) * side + side / 2;
        let (near, far) = (clear_at(n, front), clear_at(n, 0));
        assert!(
            near > 0.55 && far < 0.35,
            "{n}: near {near:.2}, far {far:.2}"
        );
    }
}
