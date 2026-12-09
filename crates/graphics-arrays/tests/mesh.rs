//! Mesh indices, 16-bit while they fit and 32-bit beyond, and the
//! light a mesh gives off.

use graphics_arrays::{glow, indices};
use graphics_math::Indices;

#[test]
fn indices_of_a_small_mesh_are_16_bit() {
    assert_eq!(
        indices(&[0, 1, 2, 2, 1, 3], 4).unwrap(),
        Indices::Short(vec![0, 1, 2, 2, 1, 3])
    );
}

#[test]
fn indices_past_65535_are_32_bit() {
    let all = indices(&[0, 65_535, 69_999], 70_000).unwrap();
    assert_eq!(all, Indices::Long(vec![0, 65_535, 69_999]));
    assert_eq!(all.bytes().len(), 12);
}

#[test]
fn indices_outside_the_vertices_are_refused() {
    assert_eq!(
        indices(&[0, 1, 70_000], 70_000).unwrap_err(),
        "mesh indices: 70000 vertices, index 70000 is out of range"
    );
    assert_eq!(
        indices(&[0, 1, -1], 3).unwrap_err(),
        "mesh indices: 3 vertices, index -1 is out of range"
    );
    assert_eq!(
        indices(&[0, 1, 5_000_000_000], 3).unwrap_err(),
        "mesh indices: 3 vertices, index 5000000000 is out of range"
    );
}

#[test]
fn glow_is_three_numbers_0_or_more() {
    assert_eq!(glow(&[1.0, 0.5, 0.0]).unwrap(), [1.0, 0.5, 0.0]);
    assert_eq!(glow(&[2.0, 2.0, 2.0]).unwrap(), [2.0, 2.0, 2.0]);
    assert_eq!(
        glow(&[1.0]).unwrap_err(),
        "glow: 1 Floats, where it takes 3 (red green blue)"
    );
    assert_eq!(
        glow(&[f64::NAN, 0.0, 0.0]).unwrap_err(),
        "glow: NaN 0 0: each must be a number, 0 or more"
    );
}
