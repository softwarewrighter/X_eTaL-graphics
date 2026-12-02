//! The walk scene offscreen: the start view against its golden, and the
//! camera moving the view.

mod common;

use common::{golden, gpu};
use graphics_image::{Size, Tolerance};
use graphics_math::{FirstPerson, Walk};
use graphics_wgpu::{Scene, SceneParams, render};

fn at(camera: FirstPerson, size: Size) -> graphics_image::Rgba8 {
    let gpu = gpu().expect("checked by the caller");
    let params = SceneParams {
        camera,
        ..Default::default()
    };
    render(&gpu, Scene::Walk, size, params).unwrap()
}

#[test]
fn the_walk_start_view_matches_its_golden() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(320, 180);
    let img = at(FirstPerson::default(), size);
    let tolerance = Tolerance {
        channel: 8,
        pixels: size.pixels() / 200,
    };
    golden()
        .check("walk", gpu.backend().name(), &img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn walking_and_looking_change_the_view() {
    if gpu().is_none() {
        return;
    }
    let size = Size::new(64, 36);
    let start = FirstPerson::default();
    let mut walked = start;
    walked.walk(
        Walk {
            forward: 1.0,
            ..Walk::default()
        },
        2.0,
    );
    let mut turned = start;
    turned.look(90.0, 0.0);
    let first = at(start, size);
    assert_ne!(first, at(walked, size), "walking forward");
    assert_ne!(first, at(turned, size), "turning right");
}
