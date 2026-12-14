//! The Quake tier through the operations: levels/rooms.glb as a tree,
//! a set of point lights (the braziers' first, casting shadows with the
//! sun), a sky and sprays, finished as the native rooms are,
//! drawn to the very goldens the native rooms scene draws (so X_eTaL,
//! which makes them through these operations, can draw them too); and
//! the operations' errors.

mod common;

use std::path::{Path, PathBuf};

use common::graphics;
use graphics_image::{Golden, Rgba8, Tolerance};
use graphics_ops::Graphics;
use graphics_room_scene::{POST, SKY};
use graphics_rooms::{RoomMap, lights, sprays};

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

fn map() -> RoomMap {
    RoomMap::parse(&std::fs::read_to_string(root().join("levels/rooms.map")).unwrap()).unwrap()
}

/// The rooms at `time` with `count` moving lights, as their ids: the
/// tree, the lights, the sky, the sprays.
fn rooms(g: &mut Graphics, count: usize, time: f64) -> Vec<i64> {
    let glb = root().join("levels/rooms.glb");
    let tree = g.trees().gltf(glb.to_str().unwrap()).unwrap();
    let rows: Vec<f64> = lights(&map(), count, time)
        .iter()
        .flat_map(|l| [&l.position[..], &[l.radius], &l.color].concat())
        .map(f64::from)
        .collect();
    let mut stage = g.staging();
    let lit = stage.lights(&rows).unwrap();
    let torches = map().torches.len() as f64;
    stage.shadows(lit, &[1.0, torches]).unwrap();
    let sky: Vec<f64> = SKY.iter().flatten().map(|&c| f64::from(c)).collect();
    let mut ids = vec![tree, lit, stage.sky(&sky).unwrap()];
    for row in sprays(&map()) {
        let spray = stage.spray(&row).unwrap();
        ids.push(stage.spray_at(spray, time).unwrap());
    }
    ids
}

fn draw(g: &mut Graphics, items: &[i64], eye: &[f64]) -> Rgba8 {
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, eye).unwrap();
    let target = g.target_create(320, 180).unwrap();
    let post = [POST.exposure, POST.bloom, POST.occlusion].map(f64::from);
    g.target_post(target, &post).unwrap();
    g.scene_render(target, camera, items).unwrap();
    g.target_read(target).unwrap()
}

#[test]
fn the_rooms_through_the_operations_draw_the_native_goldens() {
    let Some(mut g) = graphics() else { return };
    let items = rooms(&mut g, 64, 2.0);
    let (at, yaw) = map().start;
    let start = [at[0], at[1], at[2], yaw, 0.0].map(f64::from);
    let img = draw(&mut g, &items, &start);
    check(&g, "rooms-start", &img);
    let img = draw(&mut g, &items, &[7.0, 1.6, 15.0, 180.0, 12.0]);
    check(&g, "rooms-courtyard", &img);
}

#[test]
fn the_lights_sky_and_sprays_are_errors_with_messages_when_wrong() {
    let Some(mut g) = graphics() else { return };
    let mut stage = g.staging();
    assert!(stage.lights(&[1.0; 6]).unwrap_err().contains("rows of 7"));
    let lit = stage.lights(&[0.0, 1.0, 0.0, 3.0, 1.0, 1.0, 1.0]).unwrap();
    let other = stage.lights(&[]).unwrap();
    assert_eq!(
        stage.sun(lit, 1.5).unwrap_err(),
        "sun: 1.5: it must be a number from 0 to 1"
    );
    assert!(
        stage
            .shadows(lit, &[1.0])
            .unwrap_err()
            .contains("1 Floats, where it takes 2")
    );
    assert_eq!(
        stage.shadows(lit, &[0.5, 1.0]).unwrap_err(),
        "shadows: the sun 0.5: it must be 0 (no shadows) or 1"
    );
    assert_eq!(
        stage.shadows(lit, &[1.0, 9.0]).unwrap_err(),
        "shadows: 9 lights: it must be a whole number from 0 to 8"
    );
    assert_eq!(stage.shadows(lit, &[1.0, 1.0]), Ok(lit));
    assert!(stage.sky(&[0.5; 8]).unwrap_err().contains("takes 9"));
    assert!(stage.spray(&[0.5; 13]).is_ok());
    assert!(stage.spray(&[1.0; 4]).unwrap_err().contains("takes 13"));
    let target = g.target_create(16, 16).unwrap();
    assert_eq!(
        g.scene_render(target, 0, &[lit]).unwrap_err(),
        "a set of lights needs a camera (camera id 0 is none)"
    );
    let camera = g.camera_create().unwrap();
    assert_eq!(
        g.scene_render(target, camera, &[lit, other]).unwrap_err(),
        "a frame lists at most one set of lights (2 listed)"
    );
    g.release(other).unwrap();
    assert!(
        g.staging()
            .lights_set(other, &[])
            .unwrap_err()
            .contains("released")
    );
    g.scene_render(target, camera, &[lit]).unwrap();
}
