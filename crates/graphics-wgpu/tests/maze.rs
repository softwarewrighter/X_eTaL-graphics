//! The maze scene offscreen: fixed views against their goldens; and
//! moving sprites writes their instances in place (the pipeline, the
//! art and the instance buffer kept, the buffer grown only when more
//! sprites arrive than it holds).

mod common;

use common::{golden, gpu};
use glam::Vec3;
use graphics_image::{Size, Tolerance};
use graphics_math::{CELL, FirstPerson, Sprite, SpriteKind};
use graphics_scenes::Sprites;
use graphics_wgpu::{FORMAT, Scene, SceneParams, render};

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

fn row(n: usize) -> Vec<Sprite> {
    (0..n)
        .map(|i| Sprite {
            position: Vec3::new(i as f32, 0.0, 1.0),
            kind: SpriteKind::Barrel,
        })
        .collect()
}

#[test]
fn a_set_within_the_buffer_keeps_it_and_a_larger_one_grows_it() {
    let Some(gpu) = gpu() else { return };
    let mut sprites = Sprites::new((&gpu.device, &gpu.queue, FORMAT), &row(4));
    let gpu = (&gpu.device, &gpu.queue);
    assert!(!sprites.set(gpu, &row(4)), "the same count fits");
    assert!(!sprites.set(gpu, &row(1)), "fewer fit");
    assert!(!sprites.set(gpu, &row(0)), "none fit");
    assert!(sprites.set(gpu, &row(5)), "more grow the buffer");
    assert!(!sprites.set(gpu, &row(8)), "it grew to at least twice");
    assert!(sprites.set(gpu, &row(9)), "and grows again past that");
}

#[test]
fn sprites_made_with_none_grow_when_set() {
    let Some(gpu) = gpu() else { return };
    let mut sprites = Sprites::new((&gpu.device, &gpu.queue, FORMAT), &[]);
    let gpu = (&gpu.device, &gpu.queue);
    assert!(!sprites.set(gpu, &row(1)), "one fits the unused instance");
    assert!(sprites.set(gpu, &row(2)), "two grow it");
}
