//! Skinned meshes (try-3D-modelling-engines' ask T4), drawn through the operations:
//! the skinned goblin (tests/fixtures/skinned, try-3D-modelling-engines' goblin with
//! each part weighted wholly to its own node) drawn as the rigid goblin
//! is, at rest and posed by the same rows; and the tube bent smoothly
//! where its three joints hand over.

mod common;

use std::path::{Path, PathBuf};

use common::graphics;
use glam::{Quat, Vec3};
use graphics_image::{Golden, Rgba8, Tolerance};
use graphics_ops::Graphics;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

fn check(g: &Graphics, name: &str, img: &Rgba8) {
    let bless = std::env::var("XETAL_GFX_BLESS").is_ok_and(|v| v == "1");
    let golden = Golden::new(
        root().join("tests/golden"),
        root().join("work/golden"),
        bless,
    );
    let tolerance = Tolerance {
        channel: 8,
        pixels: img.size.pixels() / 200,
    };
    golden
        .check(name, g.backend(), img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

fn fixture(path: &str) -> String {
    root()
        .join("tests/fixtures")
        .join(path)
        .to_str()
        .unwrap()
        .to_string()
}

/// `tree` drawn from a first-person `eye` (x y z yaw pitch).
fn draw(g: &mut Graphics, tree: i64, eye: &[f64]) -> Rgba8 {
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, eye).unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[tree]).unwrap();
    g.target_read(target).unwrap()
}

const GOBLIN_EYE: [f64; 5] = [0.0, 0.75, 1.6, 0.0, -10.0];

/// The goblin's turns: a joint's name, its pivot and axis (the GLB's
/// frame, y up; from try-3D-modelling-engines' goblin_rig.joints.json), degrees.
const TURNS: [(&str, [f32; 3], [f32; 3], f32); 5] = [
    ("spine", [0.0, 0.46, 0.0], [1.0, 0.0, 0.0], 15.0),
    ("neck", [0.0, 0.78, 0.02], [0.0, 1.0, 0.0], 40.0),
    ("shoulder_l", [0.17, 0.74, 0.02], [-1.0, 0.0, 0.0], 70.0),
    ("elbow_l", [0.25, 0.55, 0.1], [-1.0, 0.0, 0.0], 60.0),
    ("knee_r", [-0.12, 0.26, 0.08], [1.0, 0.0, 0.0], 50.0),
];

/// The goblin's rest rows with its joints turned about their pivots
/// (a joint's node is where its parent is at rest, so its local row
/// turns about the pivot: moved by p - R p).
fn posed(g: &mut Graphics, goblin: i64) -> Vec<f64> {
    let mut rows = g.trees().rest(goblin).unwrap();
    for (name, pivot, axis, degrees) in TURNS {
        let at = (g.trees().node(goblin, name).unwrap() as usize - 1) * 13;
        let q = Quat::from_axis_angle(Vec3::from(axis), degrees.to_radians());
        let t = Vec3::from(pivot) - q * Vec3::from(pivot);
        let row = [t.x, t.y, t.z, q.x, q.y, q.z, q.w];
        for (k, f) in row.iter().enumerate() {
            rows[at + k] = f64::from(*f);
        }
    }
    rows
}

#[test]
fn the_skinned_goblin_at_rest_is_the_rigid_goblin() {
    let Some(mut g) = graphics() else { return };
    let goblin = g.trees().gltf(&fixture("skinned/goblin.glb")).unwrap();
    let img = draw(&mut g, goblin, &GOBLIN_EYE);
    // 16 parts, each its own skinned mesh: a draw each
    assert_eq!(g.metrics().draw_calls, 16);
    check(&g, "gltf-goblin", &img);
}

#[test]
fn the_rigid_and_skinned_goblins_posed_by_the_same_rows_are_one_picture() {
    let Some(mut g) = graphics() else { return };
    for path in ["sculta/goblin_rig.glb", "skinned/goblin.glb"] {
        let goblin = g.trees().gltf(&fixture(path)).unwrap();
        let rows = posed(&mut g, goblin);
        g.tree_pose(goblin, &rows).unwrap();
        let img = draw(&mut g, goblin, &GOBLIN_EYE);
        check(&g, "gltf-goblin-posed", &img);
    }
}

/// Where the two goblins are seen from.
const PAIR_EYE: [f64; 5] = [0.15, 0.8, 2.4, 0.0, -10.0];

#[test]
fn a_rigid_and_a_skinned_goblin_side_by_side_as_the_animation_demo_starts() {
    let Some(mut g) = graphics() else { return };
    // demos/08-animation.xtl's first frame: the rigid goblin to the
    // left, the skinned one to the right, posed alike
    let mut pair = Vec::new();
    for (path, x) in [
        ("sculta/goblin_rig.glb", -0.45),
        ("skinned/goblin.glb", 0.45),
    ] {
        let goblin = g.trees().gltf(&fixture(path)).unwrap();
        let mut rows = posed(&mut g, goblin);
        rows[0] = x;
        g.tree_pose(goblin, &rows).unwrap();
        pair.push(goblin);
    }
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &PAIR_EYE).unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &pair).unwrap();
    assert_eq!(g.metrics().draw_calls, 14 + 16);
    check(&g, "skinning-pair", &g.target_read(target).unwrap());
}

/// Where the tube is seen from.
const TUBE_EYE: [f64; 5] = [-0.2, 0.6, 1.3, 0.0, -5.0];

/// A joint's local row: `y` up its parent, turned `degrees` about z.
fn bent(y: f64, degrees: f64) -> [f64; 13] {
    let half = degrees.to_radians() / 2.0;
    [
        0.0,
        y,
        0.0,
        0.0,
        0.0,
        half.sin(),
        half.cos(),
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
    ]
}

#[test]
fn the_tube_bends_smoothly_at_its_joints() {
    let Some(mut g) = graphics() else { return };
    let tube = g.trees().gltf(&fixture("skinned/tube.glb")).unwrap();
    // the tube's node, the base, the bend and the tip turned 45 degrees
    let rows = [
        bent(0.0, 0.0),
        bent(0.0, 0.0),
        bent(0.4, 45.0),
        bent(0.4, 45.0),
    ]
    .concat();
    g.tree_pose(tube, &rows).unwrap();
    let img = draw(&mut g, tube, &TUBE_EYE);
    assert_eq!(g.metrics().draw_calls, 1);
    check(&g, "gltf-skinned-tube", &img);
    // hidden with its node
    let mut hidden = rows.clone();
    hidden[3..7].copy_from_slice(&[0.0; 4]);
    g.tree_pose(tube, &hidden).unwrap();
    let blank = draw(&mut g, tube, &TUBE_EYE);
    assert_ne!(blank.data, img.data);
}
