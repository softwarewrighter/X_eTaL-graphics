//! Node trees (try-3D-modelling-engines' ask T2), drawn through the operations:
//! try-3D-modelling-engines' robot arm (models/gen/robot_arm_rig.sculta, its joint
//! table robot_arm_rig.joints.json; mm, z up) built from one unit cube
//! and one unit cylinder, each part a node placed by its rest row, at
//! rest and at frame 60 of its own animation (arm_poses.anim.json).

mod common;

use std::f64::consts::{FRAC_1_SQRT_2, TAU};
use std::path::Path;

use common::graphics;
use graphics_image::{Golden, Rgba8, Tolerance};
use graphics_math::cube_mesh;
use graphics_ops::Graphics;

fn check(g: &Graphics, name: &str, img: &Rgba8) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let bless = std::env::var("XETAL_GFX_BLESS").is_ok_and(|v| v == "1");
    let golden = Golden::new(root.join("tests/golden"), root.join("work/golden"), bless);
    let tolerance = Tolerance {
        channel: 8,
        pixels: img.size.pixels() / 200,
    };
    golden
        .check(name, g.backend(), img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

/// A lit vertex: position, normal, white, no texture.
fn vertex(p: [f64; 3], n: [f64; 3]) -> Vec<f64> {
    [&p[..], &n, &[1.0, 1.0, 1.0, 0.0, 0.0, 0.0]].concat()
}

/// A unit cube centered on the origin, white.
fn cube(g: &mut Graphics) -> i64 {
    let (vertices, indices) = cube_mesh();
    let floats: Vec<f64> = vertices
        .iter()
        .flat_map(|v| vertex(v.position.map(f64::from), v.normal.map(f64::from)))
        .collect();
    let indices: Vec<i64> = indices.iter().map(|&i| i64::from(i)).collect();
    g.mesh_create(&floats, &indices).unwrap()
}

/// A cylinder of radius 1 about z, from z -0.5 to 0.5, white: 32 sides
/// and two caps.
fn cylinder(g: &mut Graphics) -> i64 {
    let sides = 32;
    let (mut floats, mut indices) = (Vec::new(), Vec::new());
    for k in 0..=sides {
        let a = TAU * k as f64 / sides as f64;
        let (c, s) = (a.cos(), a.sin());
        floats.extend(vertex([c, s, -0.5], [c, s, 0.0]));
        floats.extend(vertex([c, s, 0.5], [c, s, 0.0]));
        floats.extend(vertex([c, s, -0.5], [0.0, 0.0, -1.0]));
        floats.extend(vertex([c, s, 0.5], [0.0, 0.0, 1.0]));
    }
    floats.extend(vertex([0.0, 0.0, -0.5], [0.0, 0.0, -1.0]));
    floats.extend(vertex([0.0, 0.0, 0.5], [0.0, 0.0, 1.0]));
    let centers = (4 * (sides + 1), 4 * (sides + 1) + 1);
    for k in 0..sides {
        let (a, b) = (4 * k, 4 * (k + 1));
        indices.extend([a, b, b + 1, a, b + 1, a + 1]);
        indices.extend([centers.0, b + 2, a + 2, centers.1, a + 3, b + 3]);
    }
    g.mesh_create(&floats, &indices).unwrap()
}

const ORANGE: [f64; 3] = [0.95, 0.45, 0.08];
const GREY: [f64; 3] = [0.3, 0.32, 0.35];
const IRON: [f64; 3] = [0.22, 0.23, 0.25];
const ALUMINUM: [f64; 3] = [0.78, 0.8, 0.83];
/// Quarter turns: z onto y (about x), z onto x (about y).
const Z_TO_Y: [f64; 4] = [FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2];
const Z_TO_X: [f64; 4] = [0.0, FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2];
const NONE: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

/// A part: its parent node, cylinder or cube, center, turn, size, color.
type Part = (i64, bool, [f64; 3], [f64; 4], [f64; 3], [f64; 3]);

/// The arm's parts at rest, as robot_arm_rig.sculta builds them; parents
/// are the joint nodes 1 (the base) to 6 (wrist roll).
#[rustfmt::skip]
const PARTS: [Part; 12] = [
    (1, true, [0.0, 0.0, 8.0], NONE, [80.0, 80.0, 16.0], IRON),
    (2, true, [0.0, 0.0, 38.0], NONE, [52.0, 52.0, 44.0], ORANGE),
    (2, false, [0.0, 0.0, 66.0], NONE, [64.0, 80.0, 12.0], ORANGE),
    (2, false, [0.0, 34.0, 95.0], NONE, [64.0, 12.0, 70.0], ORANGE),
    (2, false, [0.0, -34.0, 95.0], NONE, [64.0, 12.0, 70.0], ORANGE),
    (2, true, [0.0, 0.0, 110.0], Z_TO_Y, [26.0, 26.0, 56.0], GREY),
    (3, false, [0.0, 0.0, 210.0], NONE, [44.0, 40.0, 200.0], ORANGE),
    (3, true, [0.0, 0.0, 310.0], Z_TO_Y, [22.0, 22.0, 50.0], GREY),
    (4, false, [85.0, 0.0, 310.0], NONE, [170.0, 34.0, 34.0], ORANGE),
    (4, true, [170.0, 0.0, 310.0], Z_TO_Y, [18.0, 18.0, 44.0], GREY),
    (5, true, [194.0, 0.0, 310.0], Z_TO_X, [15.0, 15.0, 28.0], ALUMINUM),
    (6, false, [213.0, 0.0, 310.0], Z_TO_X, [56.0, 22.0, 10.0], ALUMINUM),
];

/// The gripper's two fingers (wrist roll's), beside its palm.
#[rustfmt::skip]
const FINGERS: [Part; 2] = [
    (6, false, [240.0, 0.0, 290.0], Z_TO_X, [8.0, 18.0, 44.0], ALUMINUM),
    (6, false, [240.0, 0.0, 330.0], Z_TO_X, [8.0, 18.0, 44.0], ALUMINUM),
];

/// The joint table: axis, pivot, rest angle (after node 1, the base,
/// which places the arm: mm to m, z up to y up).
#[rustfmt::skip]
const JOINTS: [[f64; 7]; 5] = [
    [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, -1.0, 0.0, 0.0, 0.0, 110.0, 90.0],
    [0.0, -1.0, 0.0, 0.0, 0.0, 310.0, -90.0],
    [0.0, -1.0, 0.0, 170.0, 0.0, 310.0, 0.0],
    [1.0, 0.0, 0.0, 208.0, 0.0, 310.0, 0.0],
];

/// The arm: 6 joint nodes with no mesh, then a node a part.
fn arm(g: &mut Graphics) -> i64 {
    let (cube, cylinder) = (cube(g), cylinder(g));
    let parts: Vec<Part> = PARTS.iter().chain(&FINGERS).copied().collect();
    let mut meshes = vec![0; 6];
    let mut parents = vec![0, 1, 2, 3, 4, 5];
    // the base: a thousandth, and z up turned to y up (-90 about x)
    let mut rest = vec![0.0, 0.0, 0.0, -FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2];
    rest.extend([0.001; 3].iter().chain(&[1.0; 3]));
    let mut joints = vec![0.0; 7];
    for j in JOINTS {
        rest.extend([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ]);
        joints.extend(j);
    }
    for (parent, round, at, turn, size, color) in parts {
        meshes.push(if round { cylinder } else { cube });
        parents.push(parent);
        rest.extend(at.iter().chain(&turn).chain(&size).chain(&color));
        joints.extend([0.0; 7]);
    }
    g.tree_create(&meshes, &parents, &rest, &joints).unwrap()
}

/// The arm drawn at `angles` (none: at rest).
fn draw(g: &mut Graphics, arm: i64, angles: &[f64]) -> Rgba8 {
    if !angles.is_empty() {
        g.tree_pose(arm, angles).unwrap();
    }
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &[0.12, 0.22, 0.6, 0.0, -10.0])
        .unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[arm]).unwrap();
    assert_eq!(g.metrics().draw_calls, 2, "a draw a mesh");
    g.target_read(target).unwrap()
}

#[test]
fn the_robot_arm_at_rest() {
    let Some(mut g) = graphics() else { return };
    let arm = arm(&mut g);
    let img = draw(&mut g, arm, &[]);
    check(&g, "tree-arm-rest", &img);
}

#[test]
fn the_robot_arm_at_frame_60() {
    let Some(mut g) = graphics() else { return };
    let arm = arm(&mut g);
    let img = draw(&mut g, arm, &[30.0, 55.0, -75.0, -45.0, 20.0]);
    check(&g, "tree-arm-60", &img);
}

#[test]
fn the_rest_angles_draw_the_rest_pose() {
    let Some(mut g) = graphics() else { return };
    let arm = arm(&mut g);
    let rest = draw(&mut g, arm, &[]);
    let posed = draw(&mut g, arm, &[0.0, 90.0, -90.0, 0.0, 0.0]);
    assert!(rest.data == posed.data, "the rest angles moved the arm");
}

#[test]
fn bad_trees_and_poses_are_errors_with_messages() {
    let Some(mut g) = graphics() else { return };
    let arm = arm(&mut g);
    let cube = cube(&mut g);
    let one = [
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    ];
    assert_eq!(
        g.tree_create(&[cube, cube], &[0], &one, &[]).unwrap_err(),
        "tree: 2 meshes for 1 nodes (a lit mesh id a node, 0 for none)"
    );
    assert!(
        g.tree_create(&[arm], &[0], &one, &[])
            .unwrap_err()
            .contains("mesh")
    );
    assert_eq!(
        g.tree_pose(arm, &[1.0]).unwrap_err(),
        "tree pose: 1 Floats for 20 nodes: an angle a joint (5) or a row a node (260)"
    );
    assert!(g.tree_pose(cube, &[1.0]).is_err());
    let camera = g.camera_create().unwrap();
    let target = g.target_create(8, 8).unwrap();
    assert!(
        g.scene_render(target, 0, &[arm])
            .unwrap_err()
            .contains("a tree needs a camera")
    );
    g.release(arm).unwrap();
    assert!(g.scene_render(target, camera, &[arm]).is_err());
}
