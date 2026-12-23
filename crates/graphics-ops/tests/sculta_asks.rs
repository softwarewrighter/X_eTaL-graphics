//! What try-3D-modelling-engines asked for (its docs/xetal-graphics-asks.md, asks T5 and
//! T8), drawn through the operations: a mesh over 65,536 vertices, and
//! meshes and instances that give off light in fog.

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

/// A wall of `side` x `side` small squares facing +z, each its own four
/// vertices, colored by where it is: 4 x side x side vertices.
fn wall(side: usize) -> (Vec<f64>, Vec<i64>) {
    let size = 2.0 / side as f64;
    let mut floats = Vec::with_capacity(side * side * 48);
    let mut indices = Vec::with_capacity(side * side * 6);
    for i in 0..side * side {
        let (col, row) = ((i % side) as f64, (i / side) as f64);
        let (x, y) = (col * size - 1.0, row * size - 1.0);
        let shade = if (i % side + i / side).is_multiple_of(2) {
            1.0
        } else {
            0.6
        };
        let color = [
            shade * col / side as f64,
            shade * row / side as f64,
            shade * 0.8,
        ];
        let base = (4 * i) as i64;
        for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            floats.extend([x + dx * size, y + dy * size, 0.0, 0.0, 0.0, 1.0]);
            floats.extend(color);
            floats.extend([dx, 1.0 - dy, 0.0]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
    }
    (floats, indices)
}

#[test]
fn a_mesh_of_69696_vertices_draws_whole() {
    let Some(mut g) = graphics() else { return };
    let (floats, indices) = wall(132);
    assert_eq!(floats.len() / 12, 69_696);
    let mesh = g.mesh_create(&floats, &indices).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &[0.0, 0.0, 1.8, 0.0, 0.0])
        .unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[mesh]).unwrap();
    let img = g.target_read(target).unwrap();
    // the top rows (row 124 on, vertices past 65,535) are drawn
    let (x, y) = (img.size.width * 2 / 3, img.size.height / 8);
    let at = 4 * (y * img.size.width + x) as usize;
    let top_right = &img.data[at..at + 4];
    assert!(top_right[0] > 100, "the top row is missing: {top_right:?}");
    check(&g, "mesh-69696", &img);
}

/// The cube's arrays with every vertex `color`, moved by `by`.
fn cube_colored(color: [f64; 3], by: [f32; 3]) -> (Vec<f64>, Vec<i64>) {
    let (vertices, indices) = cube_mesh();
    let floats = vertices
        .iter()
        .flat_map(|v| {
            let at = |a: &[f32]| a.iter().map(|&f| f64::from(f)).collect::<Vec<_>>();
            let place: Vec<f32> = v.position.iter().zip(by).map(|(p, b)| p + b).collect();
            [
                at(&place),
                at(&v.normal),
                color.to_vec(),
                at(&v.uv),
                vec![0.0],
            ]
            .concat()
        })
        .collect();
    (floats, indices.iter().map(|&i| i64::from(i)).collect())
}

#[test]
fn meshes_and_instances_glow_through_fog() {
    let Some(mut g) = graphics() else { return };
    let (lit, lit_indices) = cube_colored([0.8, 0.8, 0.8], [0.0; 3]);
    let (dark, dark_indices) = cube_colored([0.05, 0.05, 0.05], [0.0; 3]);
    let (lamp, lamp_indices) = cube_colored([0.05, 0.05, 0.05], [0.0, 0.5, -1.0]);
    // a lit mesh drawn as it is, glowing
    let lamp = g.mesh_create(&lamp, &lamp_indices).unwrap();
    g.glow_set(lamp, &[1.0, 0.45, 0.1]).unwrap();
    // a plain cube, as a set of one
    let plain = g.mesh_create(&lit, &lit_indices).unwrap();
    let left = g
        .instances_create(plain, &[-1.6, 0.5, -1.0, 30.0, 1.0, 1.0, 1.0, 1.0])
        .unwrap();
    // five thin bars going back, in five colors, one set: made from a
    // glowing mesh (so glowing), then set brighter
    let neon_mesh = g.mesh_create(&dark, &dark_indices).unwrap();
    g.glow_set(neon_mesh, &[0.3, 0.3, 0.3]).unwrap();
    #[rustfmt::skip]
    let bars: Vec<f64> = (0..5).flat_map(|k| {
        let colors = [[1.0, 0.1, 0.6], [0.1, 0.9, 1.0], [0.4, 1.0, 0.2], [1.0, 0.9, 0.1], [0.6, 0.3, 1.0]];
        let z = -2.0 * k as f64;
        [1.6, 0.4, z, 0.0, 0.4].into_iter().chain(colors[k])
    }).collect();
    let neon = g.instances_create(neon_mesh, &bars).unwrap();
    g.glow_set(neon, &[1.0, 1.0, 1.0]).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &[0.0, 1.2, 3.5, 0.0, -10.0])
        .unwrap();
    g.camera_fog(camera, 0.12).unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[left, lamp, neon]).unwrap();
    check(&g, "glow-fog", &g.target_read(target).unwrap());
}

#[test]
fn glow_is_refused_for_what_cannot_give_light() {
    let Some(mut g) = graphics() else { return };
    let flat = g
        .flat_create(&[
            0.0, 0.5, 1.0, 0.0, 0.0, -0.5, -0.5, 0.0, 1.0, 0.0, 0.5, -0.5, 0.0, 0.0, 1.0,
        ])
        .unwrap();
    let camera = g.camera_create().unwrap();
    assert_eq!(
        g.glow_set(flat, &[1.0, 1.0, 1.0]).unwrap_err(),
        format!("mesh {flat} is flat: only lit meshes glow")
    );
    assert_eq!(
        g.glow_set(camera, &[1.0, 1.0, 1.0]).unwrap_err(),
        format!("id {camera} is not a lit mesh, a grid or a set of instances")
    );
    let (floats, indices) = cube_colored([1.0, 1.0, 1.0], [0.0; 3]);
    let mesh = g.mesh_create(&floats, &indices).unwrap();
    assert_eq!(
        g.glow_set(mesh, &[1.0, 1.0]).unwrap_err(),
        "glow: 2 Floats, where it takes 3 (red green blue)"
    );
    assert_eq!(
        g.glow_set(mesh, &[1.0, -1.0, 0.0]).unwrap_err(),
        "glow: 1 -1 0: each must be a number, 0 or more"
    );
}
