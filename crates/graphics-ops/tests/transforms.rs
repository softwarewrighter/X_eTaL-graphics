//! Instances with full transforms (try-3D-modelling-engines' ask T1), drawn through
//! the operations: the 100-cube field written as quaternions and three
//! scales draws as it does with yaw and one scale, and unit boxes
//! stretched and tilted make a small city block.

mod common;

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

/// The cube's arrays, its face colors or (with `white`) white all over.
fn cube(g: &mut Graphics, white: bool) -> i64 {
    let (vertices, indices) = cube_mesh();
    let floats: Vec<f64> = vertices
        .iter()
        .flat_map(|v| {
            let color = if white { [1.0; 3] } else { v.color };
            let parts = [&v.position[..], &v.normal, &color, &v.uv, &[v.layer as f32]];
            parts.concat().into_iter().map(f64::from)
        })
        .collect();
    let indices: Vec<i64> = indices.iter().map(|&i| i64::from(i)).collect();
    g.mesh_create(&floats, &indices).unwrap()
}

/// graphics-ops' goldens.rs field of 10 x 10 cubes 2.5 m apart, each
/// row as 13 Floats: the yaw as a quaternion about the vertical (yaw
/// turns -z toward +x, the opposite of the right-handed sense), the
/// scale three times.
fn field_as_transforms() -> Vec<f64> {
    let (side, gap) = (10, 2.5);
    let n = side as f64;
    (0..side * side)
        .flat_map(|i| {
            let (col, row) = ((i % side) as f64, (i / side) as f64);
            let scale = 0.6 + 0.2 * (i % 3) as f64;
            let (x, z) = ((col - (n - 1.0) / 2.0) * gap, (row - (n - 1.0) / 2.0) * gap);
            let color = [col / (n - 1.0), row / (n - 1.0), 0.5 + 0.5 * (i % 2) as f64];
            let half = -((i * 9 % 360) as f64).to_radians() / 2.0;
            let turn = [0.0, half.sin(), 0.0, half.cos()];
            [x, scale / 2.0, z]
                .into_iter()
                .chain(turn)
                .chain([scale; 3])
                .chain(color)
        })
        .collect()
}

#[test]
fn the_field_as_full_transforms_draws_as_with_yaw_and_scale() {
    let Some(mut g) = graphics() else { return };
    let mesh = cube(&mut g, false);
    let field = g.transforms_create(mesh, &field_as_transforms()).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &[0.0, 14.0, 20.0, 0.0, -35.0])
        .unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[field]).unwrap();
    assert_eq!(g.metrics().draw_calls, 1);
    check(&g, "instances-100", &g.target_read(target).unwrap());
}

/// A block of 16 towers on a 4 x 4 grid of lots 3 m apart, each a unit
/// box stretched (width, height, depth by where it is) and colored by
/// its lot; then the ground, a sign leaning 20 degrees (front right), a
/// roof slab tilted 15 degrees toward the eye, a cube turned about a diagonal (its quaternion
/// not of unit length) and a big red box hidden (quaternion 0 0 0 0)
/// in front of the eye.
fn city() -> Vec<f64> {
    let towers = (0..16).flat_map(|k: usize| {
        let (col, row) = ((k % 4) as f64, (k / 4) as f64);
        let h = (1 + k * 7 % 6) as f64;
        let (sx, sz) = (
            1.2 + 0.25 * (k % 3) as f64,
            1.2 + 0.25 * ((k + 1) % 3) as f64,
        );
        let (x, z) = ((col - 1.5) * 3.0, (row - 1.5) * 3.0);
        let color = [0.35 + 0.15 * col, 0.4 + 0.12 * row, 0.75];
        [x, h / 2.0, z, 0.0, 0.0, 0.0, 1.0, sx, h, sz]
            .into_iter()
            .chain(color)
    });
    #[rustfmt::skip]
    let more = [
        0.0, -0.05, 0.0,   0.0, 0.0, 0.0, 1.0,             14.0, 0.1, 14.0,  0.25, 0.27, 0.3,
        5.5, 1.6, 5.8,     0.0, 0.0, 0.173648, 0.984808,   0.2, 3.0, 1.2,    0.9, 0.3, 0.2,
        0.0, 6.2, 0.0,     0.130526, 0.0, 0.0, 0.991445,  4.0, 0.15, 2.0,   0.85, 0.8, 0.3,
        -5.8, 1.5, 5.5,    1.0, 1.0, 0.0, 2.0,             1.0, 1.0, 1.0,    0.3, 0.8, 0.5,
        0.0, 3.0, 8.0,     0.0, 0.0, 0.0, 0.0,             3.0, 3.0, 3.0,    1.0, 0.0, 0.0,
    ];
    towers.chain(more).collect()
}

#[test]
fn unit_boxes_stretched_and_tilted_make_a_city_block() {
    let Some(mut g) = graphics() else { return };
    let mesh = cube(&mut g, true);
    let block = g.transforms_create(mesh, &city()).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &[0.0, 9.0, 16.0, 0.0, -30.0])
        .unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[block]).unwrap();
    assert_eq!(g.metrics().draw_calls, 1);
    check(&g, "transforms-city", &g.target_read(target).unwrap());
}

#[test]
fn rows_are_written_in_the_sets_own_layout() {
    let Some(mut g) = graphics() else { return };
    let mesh = cube(&mut g, true);
    let rows = city();
    let block = g.transforms_create(mesh, &rows).unwrap();
    // rows 2 and 3 rewritten as 13 Floats each; 8 a row is refused
    g.instances_set(block, 2, &rows[26..52]).unwrap();
    assert_eq!(
        g.instances_set(block, 2, &[0.0; 16]).unwrap_err(),
        "transforms: 16 Floats is not a whole number of rows (13 a row: x y z, qx qy qz qw, sx sy sz, r g b)"
    );
    let yaw = g.instances_create(mesh, &[0.0; 8]).unwrap();
    assert!(g.instances_set(yaw, 0, &rows[..13]).is_err());
    assert_eq!(
        g.transforms_create(mesh, &rows[..12]).unwrap_err(),
        "transforms: 12 Floats is not a whole number of rows (13 a row: x y z, qx qy qz qw, sx sy sz, r g b)"
    );
}
