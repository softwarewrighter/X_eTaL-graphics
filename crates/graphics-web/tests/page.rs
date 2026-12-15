//! The page's text and sizes.

use graphics_web::page::*;
use graphics_wgpu::Scene;

#[test]
fn the_hash_picks_the_scene() {
    assert_eq!(scene_from_hash("#cube"), Scene::Cube);
    assert_eq!(scene_from_hash("#triangle"), Scene::Triangle);
    assert_eq!(scene_from_hash(""), Scene::Triangle);
    assert_eq!(scene_from_hash("#teapot"), Scene::Triangle);
    assert_eq!(scene_from_hash("#rooms"), Scene::Rooms);
    assert_eq!(scene_from_hash("#instancing"), Scene::Instancing);
}

#[test]
fn the_banner_names_the_scene_and_the_gpu() {
    let f = wgpu::TextureFormat::Bgra8UnormSrgb;
    assert_eq!(
        banner(Scene::Cube, "", f),
        "cube on webgpu (the browser's GPU), Bgra8UnormSrgb"
    );
    assert_eq!(
        banner(Scene::Triangle, "Apple M1", f),
        "triangle on webgpu (Apple M1), Bgra8UnormSrgb"
    );
}

#[test]
fn device_pixels_follow_the_ratio_and_are_never_zero() {
    assert_eq!(device_size((480.0, 360.0), 2.0), (960, 720));
    assert_eq!(device_size((100.4, 0.0), 1.0), (100, 1));
}

#[test]
fn the_build_is_named() {
    assert!(build_text().starts_with("Build ("));
}

#[test]
fn each_scene_says_what_its_keys_do() {
    assert_eq!(keys(Scene::Triangle), "");
    assert!(keys(Scene::Instancing).contains("1 to 4"));
    let rooms = keys(Scene::Rooms);
    for k in ["click", "WASD", "1 to 4", "h", "f"] {
        assert!(rooms.contains(k), "{rooms}");
    }
    assert!(keys(Scene::Maze).contains("click"));
}
