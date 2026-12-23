//! Materials (try-3D-modelling-engines' ask T6), drawn through the operations:
//! spheres of glTF's metal-roughness (metallic across, roughness down),
//! and translucent panes blended over an opaque box in the right order
//! whatever order they are given in.

mod common;

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use common::graphics;
use graphics_image::{Golden, Rgba8, Tolerance};
use graphics_math::cube_mesh;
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

/// A lit vertex: position, normal, white, no texture.
fn vertex(p: [f64; 3], n: [f64; 3]) -> Vec<f64> {
    [&p[..], &n, &[1.0, 1.0, 1.0, 0.0, 0.0, 0.0]].concat()
}

/// A sphere of radius 0.5 at the origin, white: 16 rings of 32.
fn sphere(g: &mut Graphics) -> i64 {
    let (rings, segments) = (16, 32);
    let mut floats = Vec::new();
    for i in 0..=rings {
        let theta = PI * i as f64 / rings as f64;
        for j in 0..=segments {
            let phi = 2.0 * PI * j as f64 / segments as f64;
            let n = [
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            ];
            floats.extend(vertex(n.map(|c| 0.5 * c), n));
        }
    }
    let mut indices = Vec::new();
    for i in 0..rings {
        for j in 0..segments {
            let a = i * (segments + 1) + j;
            let b = a + segments + 1;
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    g.mesh_create(&floats, &indices).unwrap()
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

/// One full-transform row: at `at`, unturned, scaled `size`, `color`.
fn row(at: [f64; 3], size: [f64; 3], color: [f64; 3]) -> Vec<f64> {
    [&at[..], &[0.0, 0.0, 0.0, 1.0], &size, &color].concat()
}

const GOLD: [f64; 3] = [0.9, 0.6, 0.25];
const METALLIC: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const ROUGHNESS: [f64; 4] = [0.1, 0.35, 0.6, 0.9];

fn draw(g: &mut Graphics, items: &[i64], eye: &[f64]) -> Rgba8 {
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, eye).unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, items).unwrap();
    g.target_read(target).unwrap()
}

#[test]
fn spheres_of_metal_and_roughness() {
    let Some(mut g) = graphics() else { return };
    let ball = sphere(&mut g);
    let mut sets = Vec::new();
    for (r, &roughness) in ROUGHNESS.iter().enumerate() {
        for (m, &metallic) in METALLIC.iter().enumerate() {
            let at = [1.2 * (m as f64 - 2.0), 1.8 - 1.2 * r as f64, 0.0];
            let set = g.transforms_create(ball, &row(at, [1.0; 3], GOLD)).unwrap();
            g.material_set(set, &[metallic, roughness]).unwrap();
            sets.push(set);
        }
    }
    let img = draw(&mut g, &sets, &[0.0, 0.0, 5.5, 0.0, 0.0]);
    assert_eq!(g.metrics().draw_calls, 20);
    check(&g, "materials-spheres", &img);
}

/// An opaque red box behind a green pane and a nearer blue one (each
/// half opaque): their sets, nearest first.
fn glass(g: &mut Graphics) -> [i64; 3] {
    let cube = cube(g);
    let pane = |g: &mut Graphics, z: f64, x: f64, color: [f64; 3]| {
        let set = g
            .transforms_create(cube, &row([x, 1.5, z], [2.0, 1.4, 0.05], color))
            .unwrap();
        g.material_set(set, &[0.0, 0.5, 0.5]).unwrap();
        set
    };
    let blue = pane(g, -1.0, -0.4, [0.1, 0.2, 1.0]);
    let green = pane(g, -2.5, 0.4, [0.1, 0.9, 0.2]);
    let red = g
        .transforms_create(cube, &row([0.0, 1.5, -4.5], [1.6; 3], [1.0, 0.1, 0.1]))
        .unwrap();
    [blue, green, red]
}

#[test]
fn translucent_panes_blend_far_first_whatever_the_order_given() {
    let Some(mut g) = graphics() else { return };
    let [blue, green, red] = glass(&mut g);
    let eye = [0.0, 1.5, 2.0, 0.0, 0.0];
    let given = draw(&mut g, &[blue, green, red], &eye);
    let sorted = draw(&mut g, &[red, green, blue], &eye);
    assert!(
        given.data == sorted.data,
        "the order given changed the picture"
    );
    check(&g, "materials-glass", &given);
}

#[test]
fn bad_materials_are_errors_with_messages() {
    let Some(mut g) = graphics() else { return };
    let ball = sphere(&mut g);
    assert_eq!(
        g.material_set(ball, &[0.5, 2.0]).unwrap_err(),
        "material: 0.5 2: each must be a number from 0 to 1"
    );
    assert!(
        g.material_set(ball, &[0.5])
            .unwrap_err()
            .contains("takes 2 or 3")
    );
    let flat = g
        .flat_create(&[
            0.0, 0.5, 1.0, 0.0, 0.0, -0.5, -0.5, 0.0, 1.0, 0.0, 0.5, -0.5, 0.0, 0.0, 1.0,
        ])
        .unwrap();
    assert_eq!(
        g.material_set(flat, &[0.5, 0.5]).unwrap_err(),
        format!("mesh {flat} is flat: only lit meshes have a material")
    );
    let camera = g.camera_create().unwrap();
    assert_eq!(
        g.material_set(camera, &[0.5, 0.5]).unwrap_err(),
        format!("id {camera} is not a lit mesh, a grid or a set of instances")
    );
    // a lit mesh and a grid take one too
    g.material_set(ball, &[1.0, 0.2, 0.8]).unwrap();
}
