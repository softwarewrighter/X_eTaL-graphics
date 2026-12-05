//! The scenes drawn through the operations, as an X_eTaL program would
//! draw them (arrays in, ids back), match the goldens the renderer's
//! own scenes are held to.

mod common;

use std::path::Path;

use common::graphics;
use graphics_image::{Golden, Rgba8, Tolerance};
use graphics_math::{CELL, Level, cube_mesh};
use graphics_ops::Graphics;

const MAZE: &str = include_str!("../../../levels/maze.map");

/// The goldens graphics-wgpu's own scene tests use.
fn golden() -> Golden {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let bless = std::env::var("XETAL_GFX_BLESS").is_ok_and(|v| v == "1");
    Golden::new(root.join("tests/golden"), root.join("work/golden"), bless)
}

fn check(g: &Graphics, name: &str, img: &Rgba8) {
    let tolerance = Tolerance {
        channel: 8,
        pixels: img.size.pixels() / 200,
    };
    golden()
        .check(name, g.backend(), img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_triangle_through_the_operations_matches_its_golden() {
    let Some(mut g) = graphics() else { return };
    let target = g.target_create(256, 256).unwrap();
    #[rustfmt::skip]
    let flat = g.flat_create(&[
        0.0, 0.7, 1.0, 0.0, 0.0,
        -0.7, -0.6, 0.0, 1.0, 0.0,
        0.7, -0.6, 0.0, 0.0, 1.0,
    ]).unwrap();
    g.scene_render(target, 0, &[flat]).unwrap();
    check(&g, "triangle", &g.target_read(target).unwrap());
}

/// The cube as a lit mesh's arrays: 12 Floats a vertex, and indices.
fn cube_arrays() -> (Vec<f64>, Vec<i64>) {
    let (vertices, indices) = cube_mesh();
    let floats: Vec<f64> = vertices
        .iter()
        .flat_map(|v| {
            let mut f = Vec::with_capacity(12);
            f.extend(
                v.position
                    .iter()
                    .chain(&v.normal)
                    .chain(&v.color)
                    .chain(&v.uv),
            );
            f.push(v.layer as f32);
            f.into_iter().map(f64::from)
        })
        .collect();
    (floats, indices.iter().map(|&i| i64::from(i)).collect())
}

#[test]
fn the_cube_through_the_operations_matches_its_golden() {
    let Some(mut g) = graphics() else { return };
    let (floats, indices) = cube_arrays();
    let target = g.target_create(320, 240).unwrap();
    let mesh = g.mesh_create(&floats, &indices).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_orbit(camera, 30.0).unwrap();
    g.scene_render(target, camera, &[mesh]).unwrap();
    check(&g, "cube-30", &g.target_read(target).unwrap());
}

/// The maze as three arrays: cell codes, cell light (0 to 1), and
/// sprites as x, z, kind triples.
fn maze_arrays() -> (Level, Vec<i64>, Vec<f64>, Vec<f64>) {
    let level = Level::parse(MAZE).unwrap();
    let (w, d) = (level.grid.width as i32, level.grid.depth as i32);
    let cells = (0..d).flat_map(|z| (0..w).map(move |x| (x, z)));
    let codes = cells
        .clone()
        .map(|(x, z)| i64::from(level.grid.code(x, z)))
        .collect();
    let light = cells
        .map(|(x, z)| f64::from(level.grid.light(x, z)))
        .collect();
    let sprites = level
        .sprites
        .iter()
        .flat_map(|s| [s.position.x, s.position.z, s.kind as u32 as f32].map(f64::from))
        .collect();
    (level, codes, light, sprites)
}

fn render_maze(name: &str, eye: [f64; 5]) {
    let Some(mut g) = graphics() else { return };
    let (level, codes, light, sprites) = maze_arrays();
    let (w, d) = (level.grid.width as i64, level.grid.depth as i64);
    let grid = g.grid_create(w, d, &codes, &light).unwrap();
    let sprites = g.sprites_create(&sprites).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &eye).unwrap();
    g.camera_fog(camera, 0.12).unwrap();
    let target = g.target_create(320, 180).unwrap();
    g.scene_render(target, camera, &[grid, sprites]).unwrap();
    check(&g, name, &g.target_read(target).unwrap());
}

#[test]
fn the_maze_start_through_the_operations_matches_its_golden() {
    let start = Level::parse(MAZE).unwrap().start;
    let p = start.position;
    let eye = [p.x, p.y, p.z, start.yaw_deg, start.pitch_deg].map(f64::from);
    render_maze("maze-start", eye);
}

#[test]
fn the_maze_sprites_through_the_operations_match_their_golden() {
    let c = f64::from(CELL);
    render_maze("maze-sprites", [9.5 * c, 1.6, 10.5 * c, 270.0, -5.0]);
}

#[test]
fn the_maze_sprites_moved_with_sets_match_their_golden() {
    // Made with none, then set: grown; set to one, then back: in place.
    let Some(mut g) = graphics() else { return };
    let (level, codes, light, sprites) = maze_arrays();
    let (w, d) = (level.grid.width as i64, level.grid.depth as i64);
    let grid = g.grid_create(w, d, &codes, &light).unwrap();
    let id = g.sprites_create(&[]).unwrap();
    g.sprites_set(id, &sprites).unwrap();
    g.sprites_set(id, &sprites[..3]).unwrap();
    g.sprites_set(id, &sprites).unwrap();
    let camera = g.camera_create().unwrap();
    let c = f64::from(CELL);
    g.camera_first_person(camera, &[9.5 * c, 1.6, 10.5 * c, 270.0, -5.0])
        .unwrap();
    g.camera_fog(camera, 0.12).unwrap();
    let target = g.target_create(320, 180).unwrap();
    g.scene_render(target, camera, &[grid, id]).unwrap();
    check(&g, "maze-sprites", &g.target_read(target).unwrap());
}

/// `side` x `side` cubes on the ground, `gap` apart, centered on the
/// origin: each turned, sized and colored by where it is.
fn field(side: usize, gap: f64) -> Vec<f64> {
    let n = side as f64;
    (0..side * side)
        .flat_map(|i| {
            let (col, row) = ((i % side) as f64, (i / side) as f64);
            let scale = 0.6 + 0.2 * (i % 3) as f64;
            let (x, z) = ((col - (n - 1.0) / 2.0) * gap, (row - (n - 1.0) / 2.0) * gap);
            let color = [col / (n - 1.0), row / (n - 1.0), 0.5 + 0.5 * (i % 2) as f64];
            [x, scale / 2.0, z, (i * 9 % 360) as f64, scale]
                .into_iter()
                .chain(color)
        })
        .collect()
}

/// Draws `rows` instances of the cube from `eye` (x y z yaw pitch).
fn render_field(g: &mut Graphics, rows: &[f64], eye: [f64; 5]) -> (i64, i64, i64) {
    let (floats, indices) = cube_arrays();
    let mesh = g.mesh_create(&floats, &indices).unwrap();
    let field = g.instances_create(mesh, rows).unwrap();
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, &eye).unwrap();
    let target = g.target_create(320, 240).unwrap();
    g.scene_render(target, camera, &[field]).unwrap();
    (target, camera, field)
}

#[test]
fn a_hundred_cubes_in_one_draw_match_their_golden() {
    let Some(mut g) = graphics() else { return };
    let (target, _, _) = render_field(&mut g, &field(10, 2.5), [0.0, 14.0, 20.0, 0.0, -35.0]);
    assert_eq!(g.metrics().draw_calls, 1);
    check(&g, "instances-100", &g.target_read(target).unwrap());
}

#[test]
fn ten_thousand_cubes_in_one_draw_match_their_golden() {
    let Some(mut g) = graphics() else { return };
    let (target, _, _) = render_field(&mut g, &field(100, 1.2), [0.0, 60.0, 75.0, 0.0, -40.0]);
    assert_eq!(g.metrics().draw_calls, 1);
    check(&g, "instances-10000", &g.target_read(target).unwrap());
}

#[test]
fn a_partial_update_draws_as_the_rows_made_anew_and_counts_its_bytes() {
    let Some(mut g) = graphics() else { return };
    let eye = [0.0, 14.0, 20.0, 0.0, -35.0];
    let rows = field(10, 2.5);
    // rows 40 to 59 lifted 2 m and turned a quarter
    let mut moved = rows.clone();
    for row in moved.chunks_mut(8).skip(40).take(20) {
        row[1] += 2.0;
        row[3] += 90.0;
    }
    let (target, camera, field) = render_field(&mut g, &rows, eye);
    let camera_bytes = g.metrics().bytes_uploaded;
    g.instances_set(field, 40, &moved[40 * 8..60 * 8]).unwrap();
    g.scene_render(target, camera, &[field]).unwrap();
    assert_eq!(g.metrics().bytes_uploaded, camera_bytes + 20 * 32);
    let updated = g.target_read(target).unwrap();
    g.scene_render(target, camera, &[field]).unwrap();
    assert_eq!(g.metrics().bytes_uploaded, camera_bytes, "counted once");
    let (anew, _, _) = render_field(&mut g, &moved, eye);
    assert_eq!(updated.data, g.target_read(anew).unwrap().data);
}
