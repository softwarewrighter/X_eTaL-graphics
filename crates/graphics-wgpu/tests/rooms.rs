//! The rooms scene offscreen (levels/rooms.glb under a sky, lit by
//! moving point lights through clustered forward shading, fire and a
//! fountain; the sun and the braziers' lights casting shadows; drawn in
//! HDR and finished): fixed views at fixed times against their goldens,
//! the shadows where the sun puts them (unfinished, as they were drawn
//! before frames were finished), and the same time drawing the same
//! picture.

mod common;

use common::{golden, gpu};
use glam::Vec3;
use graphics_image::{Rgba8, Size, Tolerance};
use graphics_math::FirstPerson;
use graphics_wgpu::{RoomsParams, Scene, SceneParams, render};

fn draw(camera: FirstPerson, lights: usize, time: f64) -> Option<(Rgba8, &'static str)> {
    drawn(camera, (lights, time), true)
}

fn drawn(
    camera: FirstPerson,
    (lights, time): (usize, f64),
    finished: bool,
) -> Option<(Rgba8, &'static str)> {
    let gpu = gpu()?;
    let params = SceneParams {
        camera,
        rooms: RoomsParams {
            lights,
            time,
            shadows: true,
            finished,
        },
        ..Default::default()
    };
    let img = render(&gpu, Scene::Rooms, Size::new(320, 180), params).unwrap();
    Some((img, gpu.backend().name()))
}

fn check(name: &str, camera: FirstPerson, lights: usize, time: f64) {
    check_drawn(name, drawn(camera, (lights, time), true));
}

fn check_drawn(name: &str, drawn: Option<(Rgba8, &'static str)>) {
    let Some((img, backend)) = drawn else {
        return;
    };
    let tolerance = Tolerance {
        channel: 8,
        pixels: img.size.pixels() / 200,
    };
    golden()
        .check(name, backend, &img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

fn start() -> FirstPerson {
    Scene::Rooms.start().expect("a first-person scene")
}

#[test]
fn the_rooms_start_view_matches_its_golden() {
    check("rooms-start", start(), 64, 2.0);
}

#[test]
fn the_courtyard_under_the_sky_matches_its_golden() {
    // in the doorway to the courtyard, looking south at the fountain
    let at = Vec3::new(7.0, 1.6, 15.0);
    check(
        "rooms-courtyard",
        FirstPerson::new(at, 180.0, 12.0),
        64,
        2.0,
    );
}

#[test]
fn a_thousand_lights_match_their_golden() {
    // the gallery, from its west end
    let at = Vec3::new(17.0, 1.6, 9.0);
    check("rooms-1024", FirstPerson::new(at, 90.0, -5.0), 1024, 2.0);
}

#[test]
fn the_same_time_draws_the_same_picture_and_time_moves_it() {
    let Some((a, _)) = draw(start(), 64, 2.0) else {
        return;
    };
    let (b, _) = draw(start(), 64, 2.0).unwrap();
    let (c, _) = draw(start(), 64, 3.0).unwrap();
    assert!(a.data == b.data, "the same time drew differently");
    assert!(a.data != c.data, "the lights did not move");
}

#[test]
fn the_sun_casts_the_walls_and_fountain_onto_the_courtyard() {
    // above the doorway, looking down at the courtyard, braziers alone
    let view = FirstPerson::new(Vec3::new(7.0, 2.3, 15.5), 180.0, -40.0);
    let Some((img, backend)) = drawn(view, (0, 2.0), false) else {
        return;
    };
    let light = |x: u32, y: u32| {
        let at = ((y * img.size.width + x) * 4) as usize;
        img.data[at..at + 3]
            .iter()
            .map(|&c| u32::from(c))
            .sum::<u32>()
    };
    check_drawn("rooms-shadows", Some((img.clone(), backend)));
    // the floor along the east wall and the pool beside the fountain,
    // in their shadows, against the sunlit floor by the doorway
    let sun = light(160, 110);
    for (x, y) in [(10, 45), (160, 50)] {
        let shade = light(x, y);
        assert!(
            shade * 3 < sun * 2,
            "({x}, {y}): shadow {shade}, sunlit {sun}"
        );
    }
}
