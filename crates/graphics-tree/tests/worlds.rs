//! A pose's world transforms, as skinning reads them: the same pose the
//! rows draw, kept whole (a hidden node's world is still its place).

use glam::{Mat4, Quat, Vec3};
use graphics_tree::Tree;

/// A row at x y z turned `q`, scale 1, white.
fn row(x: f64, y: f64, z: f64, q: [f64; 4]) -> [f64; 13] {
    [
        x, y, z, q[0], q[1], q[2], q[3], 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    ]
}

const NONE: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

#[test]
fn the_worlds_are_the_rows_drawn() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let local = [
        row(1.0, 0.0, 0.0, [0.0, 0.0, s, s]),
        row(2.0, 0.0, 0.0, NONE),
    ]
    .concat();
    let tree = Tree::new(&[0, 1], &local, &[]).unwrap();
    let posed = tree.posed(&local).unwrap();
    assert_eq!(posed.rows, tree.pose(&local).unwrap());
    // the child, 2 along its parent's x, which is turned to y
    let child = posed.world[1].transform_point3(Vec3::ZERO);
    assert!(
        (child - Vec3::new(1.0, 2.0, 0.0)).length() < 1e-6,
        "{child}"
    );
    let expected = Mat4::from_rotation_translation(
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        Vec3::new(1.0, 2.0, 0.0),
    );
    assert!(posed.world[1].abs_diff_eq(expected, 1e-6));
}

#[test]
fn a_hidden_node_keeps_its_world() {
    let local = [row(0.0, 1.0, 0.0, [0.0; 4]), row(0.0, 0.0, 3.0, NONE)].concat();
    let tree = Tree::new(&[0, 1], &local, &[]).unwrap();
    let posed = tree.posed(&local).unwrap();
    assert_eq!(&posed.rows[0][3..7], &[0.0; 4]);
    assert_eq!(posed.world[0], Mat4::from_translation(Vec3::Y));
    assert_eq!(posed.world[1].w_axis.truncate(), Vec3::new(0.0, 1.0, 3.0));
}

#[test]
fn angles_give_worlds_too_and_bad_values_are_errors() {
    let rest = [row(0.0, 0.0, 0.0, NONE), row(1.0, 0.0, 0.0, NONE)].concat();
    // the child turns about z through the origin
    let joints = [[0.0; 7], [0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0]].concat();
    let tree = Tree::new(&[0, 1], &rest, &joints).unwrap();
    let posed = tree.posed(&[90.0]).unwrap();
    assert_eq!(posed.rows, tree.pose(&[90.0]).unwrap());
    assert_eq!(posed.world.len(), 2);
    assert!(tree.posed(&[1.0, 2.0, 3.0]).is_err());
}
