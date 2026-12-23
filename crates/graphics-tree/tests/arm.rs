//! try-3D-modelling-engines' robot arm (models/gen/robot_arm_rig.joints.json, mm, z
//! up) posed by its own animation's frame 60 (arm_poses.anim.json):
//! each joint's pivot, carried by its parent, lands where try-3D-modelling-engines'
//! check says.

use glam::Vec3;
use graphics_tree::Tree;

/// The arm's five joints, a node each (parents from 1, 0 none): rest
/// transforms the identity, joints as axis x y z, pivot x y z, rest angle.
fn arm() -> Tree {
    let identity = [
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    ];
    let rest: Vec<f64> = (0..5).flat_map(|_| identity).collect();
    #[rustfmt::skip]
    let joints = [
        0.0, 0.0, 1.0,   0.0, 0.0, 0.0,      0.0,
        0.0, -1.0, 0.0,  0.0, 0.0, 110.0,    90.0,
        0.0, -1.0, 0.0,  0.0, 0.0, 310.0,    -90.0,
        0.0, -1.0, 0.0,  170.0, 0.0, 310.0,  0.0,
        1.0, 0.0, 0.0,   208.0, 0.0, 310.0,  0.0,
    ];
    Tree::new(&[0, 1, 2, 3, 4], &rest, &joints).unwrap()
}

const PIVOTS: [[f32; 3]; 5] = [
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 110.0],
    [0.0, 0.0, 310.0],
    [170.0, 0.0, 310.0],
    [208.0, 0.0, 310.0],
];

/// Where each joint's pivot is in the world, carried by its parent.
fn pivots(tree: &Tree, angles: &[f64]) -> Vec<Vec3> {
    let world = tree.world(&tree.angled(angles).unwrap());
    let parents = [None, Some(0), Some(1), Some(2), Some(3)];
    PIVOTS
        .iter()
        .zip(parents)
        .map(|(p, parent)| match parent {
            Some(k) => world[k].transform_point3(Vec3::from(*p)),
            None => Vec3::from(*p),
        })
        .collect()
}

#[test]
fn frame_60_puts_every_pivot_where_try_sculta_checks_it() {
    let check = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 110.0],
        [99.346, 57.358, 273.83],
        [237.692, 137.232, 215.687],
        [251.6, 145.261, 181.247],
    ];
    let got = pivots(&arm(), &[30.0, 55.0, -75.0, -45.0, 20.0]);
    for (g, c) in got.iter().zip(check) {
        assert!(g.distance(Vec3::from(c)) < 0.01, "{g} against {c:?}");
    }
}

#[test]
fn at_the_rest_angles_nothing_moves() {
    let got = pivots(&arm(), &[0.0, 90.0, -90.0, 0.0, 0.0]);
    for (g, p) in got.iter().zip(PIVOTS) {
        assert!(g.distance(Vec3::from(p)) < 1e-4, "{g} against {p:?}");
    }
}
