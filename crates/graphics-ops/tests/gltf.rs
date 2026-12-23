//! glTF models (try-3D-modelling-engines' ask T3), drawn through the operations:
//! try-3D-modelling-engines' robot arm, goblin and coastal castle
//! (tests/fixtures/sculta) loaded as node trees, a node turned by name;
//! and the textured fixture (tests/fixtures/textured) with its maps.

mod common;

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use common::graphics;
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

fn fixture(name: &str) -> String {
    let path = root().join("tests/fixtures/sculta").join(name);
    path.to_str().unwrap().to_string()
}

fn textured() -> String {
    let path = root().join("tests/fixtures/textured/textured.glb");
    path.to_str().unwrap().to_string()
}

/// `tree` drawn from a first-person `eye` (x y z yaw pitch).
fn draw(g: &mut Graphics, tree: i64, eye: &[f64]) -> Rgba8 {
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, eye).unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[tree]).unwrap();
    g.target_read(target).unwrap()
}

const ARM_EYE: [f64; 5] = [0.12, 0.22, 0.6, 0.0, -10.0];

#[test]
fn the_robot_arm_glb_at_rest() {
    let Some(mut g) = graphics() else { return };
    let arm = g.trees().gltf(&fixture("robot_arm_rig.glb")).unwrap();
    let img = draw(&mut g, arm, &ARM_EYE);
    // 7 meshes, a draw each, however many nodes share them
    assert_eq!(g.metrics().draw_calls, 7);
    check(&g, "gltf-arm-rest", &img);
}

#[test]
fn the_robot_arms_waist_turned_by_name() {
    let Some(mut g) = graphics() else { return };
    let arm = g.trees().gltf(&fixture("robot_arm_rig.glb")).unwrap();
    let waist = g.trees().node(arm, "waist").unwrap();
    let mut rows = g.trees().rest(arm).unwrap();
    // the waist's turn: 60 degrees about the vertical (y up)
    let half = (60.0 * PI / 180.0) / 2.0;
    let at = (waist as usize - 1) * 13;
    rows[at + 3..at + 7].copy_from_slice(&[0.0, half.sin(), 0.0, half.cos()]);
    g.tree_pose(arm, &rows).unwrap();
    let img = draw(&mut g, arm, &ARM_EYE);
    check(&g, "gltf-arm-turned", &img);
}

#[test]
fn the_goblins_eyes_glow() {
    let Some(mut g) = graphics() else { return };
    let goblin = g.trees().gltf(&fixture("goblin_rig.glb")).unwrap();
    let img = draw(&mut g, goblin, &[0.0, 0.75, 1.6, 0.0, -10.0]);
    check(&g, "gltf-goblin", &img);
}

/// Where the textured fixture is seen from.
const TEXTURED_EYE: [f64; 5] = [0.0, 1.0, 2.4, 0.0, -12.0];

#[test]
fn the_textured_cube_and_panel_with_their_maps() {
    let Some(mut g) = graphics() else { return };
    let tree = g.trees().gltf(&textured()).unwrap();
    let img = draw(&mut g, tree, &TEXTURED_EYE);
    // two meshes, a draw each
    assert_eq!(g.metrics().draw_calls, 2);
    check(&g, "gltf-textured", &img);
}

#[test]
fn the_coastal_castle_whole() {
    let Some(mut g) = graphics() else { return };
    let castle = g.trees().gltf(&fixture("castle_coast.glb")).unwrap();
    let img = draw(&mut g, castle, &[0.0, 45.0, 125.0, 0.0, -18.0]);
    check(&g, "gltf-castle", &img);
}

#[test]
fn bad_loads_and_names_are_errors_with_messages() {
    let Some(mut g) = graphics() else { return };
    let missing = g.trees().gltf("no/such.glb").unwrap_err();
    assert!(missing.starts_with("no/such.glb: "), "{missing}");
    let readme = g.trees().gltf(&fixture("README.md")).unwrap_err();
    assert!(readme.contains("not a glTF 2.0"), "{readme}");
    let arm = g.trees().gltf(&fixture("robot_arm_rig.glb")).unwrap();
    assert_eq!(
        g.trees().node(arm, "tail").unwrap_err(),
        format!("tree {arm} has no node named \"tail\"")
    );
    assert_eq!(g.trees().node(arm, "robot_arm_rig").unwrap(), 1);
    assert_eq!(g.trees().rest(arm).unwrap().len(), 15 * 13);
    // a glTF tree has no joints: it is posed by rows
    assert!(
        g.tree_pose(arm, &[30.0])
            .unwrap_err()
            .contains("a row a node (195)")
    );
    let camera = g.camera_create().unwrap();
    assert!(g.trees().rest(camera).is_err());
    g.release(arm).unwrap();
    assert!(g.trees().node(arm, "waist").is_err());
}
