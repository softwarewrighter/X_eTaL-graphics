//! Headless rendering checked against committed goldens (plan P7).
//! Skips with a message when this host has no adapter. XETAL_GFX_BACKEND
//! picks the backend (`just goldens-kk`, `just goldens-mvk` on macOS).

mod common;

use common::{golden, gpu};
use graphics_image::{Rgba8, Size, Tolerance};
use graphics_wgpu::{Scene, SceneParams, render};

fn pixel(img: &Rgba8, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * img.size.width + x) * 4) as usize;
    img.data[i..i + 4].try_into().unwrap()
}

#[test]
fn the_triangle_renders_at_the_requested_size() {
    let Some(gpu) = gpu() else { return };
    let img = render(
        &gpu,
        Scene::Triangle,
        Size::new(96, 64),
        SceneParams::default(),
    )
    .unwrap();
    assert_eq!(img.size, Size::new(96, 64));
    assert_eq!(img.data.len(), 96 * 64 * 4);
}

#[test]
fn the_triangle_covers_the_center_and_not_the_corners() {
    let Some(gpu) = gpu() else { return };
    let img = render(
        &gpu,
        Scene::Triangle,
        Size::new(128, 128),
        SceneParams::default(),
    )
    .unwrap();
    let corner = pixel(&img, 0, 0);
    let center = pixel(&img, 64, 64);
    assert_eq!(corner, pixel(&img, 127, 0));
    assert_ne!(center, corner);
    assert_eq!(center[3], 255);
}

#[test]
fn the_triangle_matches_its_golden() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(256, 256);
    let img = render(&gpu, Scene::Triangle, size, SceneParams::default()).unwrap();
    let tolerance = Tolerance {
        channel: 8,
        pixels: size.pixels() / 200,
    };
    golden()
        .check("triangle", gpu.backend().name(), &img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn scene_names_parse_and_unknown_ones_are_rejected() {
    assert_eq!("triangle".parse::<Scene>(), Ok(Scene::Triangle));
    assert_eq!("cube".parse::<Scene>(), Ok(Scene::Cube));
    assert_eq!("walk".parse::<Scene>(), Ok(Scene::Walk));
    assert_eq!("maze".parse::<Scene>(), Ok(Scene::Maze));
    assert_eq!("instancing".parse::<Scene>(), Ok(Scene::Instancing));
    assert_eq!("rooms".parse::<Scene>(), Ok(Scene::Rooms));
    assert_eq!(
        "teapot".parse::<Scene>().unwrap_err(),
        "unknown scene 'teapot' (valid: triangle, cube, walk, maze, instancing, rooms)"
    );
}

#[test]
fn the_cube_matches_its_golden_at_30_degrees() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(320, 240);
    let img = render(
        &gpu,
        Scene::Cube,
        size,
        SceneParams {
            angle_deg: 30.0,
            ..Default::default()
        },
    )
    .unwrap();
    let tolerance = Tolerance {
        channel: 8,
        pixels: size.pixels() / 200,
    };
    golden()
        .check("cube-30", gpu.backend().name(), &img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_cube_turns_with_the_angle() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(64, 64);
    let a = render(
        &gpu,
        Scene::Cube,
        size,
        SceneParams {
            angle_deg: 0.0,
            ..Default::default()
        },
    )
    .unwrap();
    let b = render(
        &gpu,
        Scene::Cube,
        size,
        SceneParams {
            angle_deg: 45.0,
            ..Default::default()
        },
    )
    .unwrap();
    assert_ne!(a, b);
    assert_eq!(pixel(&a, 0, 0), pixel(&b, 0, 0), "the background stays");
}
