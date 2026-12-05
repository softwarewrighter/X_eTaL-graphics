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

#[test]
fn the_cube_through_the_operations_matches_its_golden() {
    let Some(mut g) = graphics() else { return };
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
    let indices: Vec<i64> = indices.iter().map(|&i| i64::from(i)).collect();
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
