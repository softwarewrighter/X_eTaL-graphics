//! The maze scene offscreen: two fixed views against their goldens.

mod common;

use common::{golden, gpu};
use glam::Vec3;
use graphics_image::{Size, Tolerance};
use graphics_math::{CELL, FirstPerson};
use graphics_wgpu::{Scene, SceneParams, render};

fn check(name: &str, camera: FirstPerson) {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(320, 180);
    let params = SceneParams {
        camera,
        ..Default::default()
    };
    let img = render(&gpu, Scene::Maze, size, params).unwrap();
    let tolerance = Tolerance {
        channel: 8,
        pixels: size.pixels() / 200,
    };
    golden()
        .check(name, gpu.backend().name(), &img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_maze_start_view_matches_its_golden() {
    check(
        "maze-start",
        Scene::Maze.start().expect("a first-person scene"),
    );
}

#[test]
fn the_view_into_the_stone_room_matches_its_golden() {
    // south of the room's doorway (column 8, row 10), looking north
    let at = Vec3::new(8.5 * CELL, 1.6, 10.5 * CELL);
    check("maze-room", FirstPerson::new(at, 0.0, 0.0));
}

#[test]
fn the_sprites_and_the_fog_match_their_golden() {
    // the bottom corridor (column 9, row 10), looking west at the lamp
    let at = Vec3::new(9.5 * CELL, 1.6, 10.5 * CELL);
    check("maze-sprites", FirstPerson::new(at, 270.0, -5.0));
}
