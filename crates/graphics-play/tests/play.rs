//! What the keys and the mouse do to the scenes, without a browser.

use graphics_math::CELL;
use graphics_play::Play;
use graphics_scene::{FieldParams, RoomsParams, Scene};

#[test]
fn a_first_person_scene_starts_where_its_level_says() {
    let mut play = Play::new(Scene::Rooms);
    let start = Scene::Rooms.start().unwrap();
    assert_eq!(play.params(0.0, 0.0).camera, start);
    play.show(Scene::Cube);
    assert_eq!(play.scene(), Scene::Cube);
    assert!(!play.first_person());
    play.show(Scene::Maze);
    assert!(play.first_person());
    assert_eq!(play.params(0.0, 0.0).camera, Scene::Maze.start().unwrap());
}

#[test]
fn held_keys_walk_and_the_walls_stop_the_walker() {
    let mut play = Play::new(Scene::Walk);
    let before = play.params(0.0, 0.0).camera.position;
    assert_eq!(play.key("KeyW", true), Some(None));
    let after = play.params(0.0, 0.05).camera.position;
    assert!((after - before).length() > 0.15, "{before} {after}");
    play.key("KeyW", false);
    let still = play.params(0.0, 0.05).camera.position;
    assert_eq!(still, after);
    // the maze: walking forward a long while ends at a wall, not through it
    let mut play = Play::new(Scene::Maze);
    let grid = Scene::Maze.level().unwrap().grid;
    play.key("ArrowUp", true);
    for _ in 0..400 {
        let p = play.params(0.0, 0.1).camera.position;
        let cell = |a: f32| (a / CELL).floor() as i32;
        assert!(
            !grid.is_wall(cell(p.x), cell(p.z)),
            "walked into a wall at {p}"
        );
    }
}

#[test]
fn the_mouse_turns_only_while_grabbed() {
    let mut play = Play::new(Scene::Rooms);
    let yaw = play.params(0.0, 0.0).camera.yaw_deg;
    play.look().mouse(100.0, 0.0);
    assert_eq!(play.params(0.0, 0.0).camera.yaw_deg, yaw);
    play.look().grab(true);
    play.look().mouse(100.0, 0.0);
    assert_ne!(play.params(0.0, 0.0).camera.yaw_deg, yaw);
}

#[test]
fn dragging_turns_without_a_grab() {
    let mut play = Play::new(Scene::Maze);
    let yaw = play.params(0.0, 0.0).camera.yaw_deg;
    play.look().drag(-50.0, 0.0);
    assert_ne!(play.params(0.0, 0.0).camera.yaw_deg, yaw);
}

#[test]
fn letting_go_of_the_mouse_lets_go_of_the_keys() {
    let mut play = Play::new(Scene::Walk);
    play.look().grab(true);
    play.key("KeyD", true);
    play.look().grab(false);
    let a = play.params(0.0, 0.0).camera.position;
    assert_eq!(play.params(0.0, 0.1).camera.position, a);
}

#[test]
fn the_instancing_keys_pick_the_count_and_the_rows_sent() {
    let mut play = Play::new(Scene::Instancing);
    assert_eq!(play.key("Digit3", true), Some(Some("10000 cubes".into())));
    assert_eq!(play.params(1.5, 0.0).field.count, FieldParams::COUNTS[2]);
    assert_eq!(play.params(1.5, 0.0).field.time, 1.5);
    let says = play.key("KeyM", true);
    assert_eq!(
        says,
        Some(Some("sending a tenth of the rows a frame".into()))
    );
    // a frame sends the next tenth, round and round
    let tenths: Vec<_> = (0..11).map(|_| play.params(0.0, 0.0).field.tenth).collect();
    let first = tenths[0].unwrap();
    for (i, t) in tenths.iter().enumerate() {
        assert_eq!(*t, Some((first + i) % 10));
    }
    // keys of other scenes do nothing here, and releases say nothing
    assert_eq!(play.key("KeyH", true), None);
    assert_eq!(play.key("Digit3", false), None);
}

#[test]
fn the_rooms_keys_pick_the_lights_shadows_and_finishing() {
    let mut play = Play::new(Scene::Rooms);
    assert_eq!(
        play.key("Digit4", true),
        Some(Some("1024 moving lights".into()))
    );
    assert_eq!(play.params(0.0, 0.0).rooms.lights, RoomsParams::LIGHTS[3]);
    assert_eq!(play.key("KeyH", true), Some(Some("shadows off".into())));
    assert_eq!(play.key("KeyF", true), Some(Some("unfinished".into())));
    let r = play.params(2.0, 0.0).rooms;
    assert_eq!((r.shadows, r.finished, r.time), (false, false, 2.0));
    assert_eq!(play.key("KeyM", true), None);
}

#[test]
fn the_cube_turns_with_time_and_ignores_keys() {
    let mut play = Play::new(Scene::Cube);
    assert_eq!(play.params(2.0, 0.0).angle_deg, 90.0);
    assert_eq!(play.key("KeyW", true), None);
}
