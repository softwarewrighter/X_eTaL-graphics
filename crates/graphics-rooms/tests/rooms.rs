//! The rooms scene's makings: levels/rooms.map read, its meshes (a
//! part a material) written as a GLB that reads back as glTF, the GLB
//! in levels/ kept the same as what the map makes, the map walkable as
//! a level, and the lights and sprays the scene moves.

use std::path::Path;

use graphics_math::Level;
use graphics_rooms::{RoomMap, lights, parts, rooms_glb, sprays};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn map() -> RoomMap {
    RoomMap::parse(&std::fs::read_to_string(root().join("levels/rooms.map")).unwrap()).unwrap()
}

#[test]
fn the_map_reads_with_its_start_torches_and_fountain() {
    let m = map();
    assert_eq!((m.width, m.depth), (16, 14));
    assert_eq!(m.start, ([3.0, 1.6, 9.0], 90.0));
    assert_eq!(m.torches, [[27.0, 0.0, 9.0], [25.0, 0.0, 23.0]]);
    assert_eq!(m.fountains, [[7.0, 0.0, 21.0]]);
    assert_eq!(
        (graphics_rooms::CELL, graphics_rooms::WALL_HEIGHT),
        (graphics_math::CELL, graphics_math::WALL_HEIGHT)
    );
}

#[test]
fn bad_maps_are_errors_naming_where() {
    assert_eq!(
        RoomMap::parse("###\n#?#\n###").unwrap_err(),
        "line 2, column 2: unknown cell '?'"
    );
    assert_eq!(
        RoomMap::parse("###\n#.#\n##").unwrap_err(),
        "line 3: 2 cells, line 1 has 3"
    );
    assert_eq!(
        RoomMap::parse("###\n#.#\n###").unwrap_err(),
        "no start (one of ^ > v <)"
    );
}

#[test]
fn the_parts_are_a_mesh_a_material() {
    let parts = parts(&map());
    let names: Vec<&str> = parts.iter().map(|p| p.name).collect();
    assert_eq!(
        names,
        [
            "floor", "ceiling", "walls", "brick", "pillars", "braziers", "fountain", "water"
        ]
    );
    for p in &parts {
        assert!(!p.indices.is_empty(), "{} is empty", p.name);
        assert!(p.indices.iter().all(|&i| (i as usize) < p.positions.len()));
        assert!(
            p.normals
                .iter()
                .all(|n| (glam::Vec3::from_array(*n).length() - 1.0).abs() < 1e-6)
        );
    }
    // a floor for each of the 147 open cells; a ceiling for the 117
    // not open to the sky (the courtyard and its pool are), and a cap on
    // each of the 77 wall cells, so the sun does not leak into the walls
    assert_eq!(parts[0].indices.len(), 147 * 6);
    assert_eq!(parts[1].indices.len(), (117 + 77) * 6);
    let water = &parts[7];
    assert!(water.material.alpha < 1.0);
    assert_eq!(water.indices.len(), 9 * 6);
}

#[test]
fn the_glb_reads_back_as_gltf_and_is_the_one_in_levels() {
    let bytes = rooms_glb(&map());
    let model = graphics_gltf::parse(&bytes).unwrap();
    assert_eq!(model.meshes.len(), 8);
    let names: Vec<&str> = model.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "floor", "ceiling", "walls", "brick", "pillars", "braziers", "fountain", "water"
        ]
    );
    let pillars = &model.meshes[4];
    assert_eq!(
        (pillars.surface.metallic, pillars.surface.shaded),
        (1.0, true)
    );
    assert!(model.meshes[7].surface.translucent());
    let kept = std::fs::read(root().join("levels/rooms.glb"))
        .expect("levels/rooms.glb (just rooms-glb makes it)");
    assert!(
        kept == bytes,
        "levels/rooms.glb is not what levels/rooms.map makes: run just rooms-glb"
    );
}

#[test]
fn the_map_is_a_level_to_walk_its_pillars_and_braziers_in_the_way() {
    let level = Level::parse(&map().level_text()).unwrap();
    assert_eq!((level.grid.width, level.grid.depth), (16, 14));
    assert!(level.grid.is_wall(2, 2), "a pillar");
    assert!(level.grid.is_wall(13, 4), "a brazier");
    assert!(!level.grid.is_wall(2, 9), "the pool is wadeable");
    assert_eq!(level.start.position.to_array(), [3.0, 1.6, 9.0]);
}

#[test]
fn the_lights_move_with_time_and_stay_over_the_rooms() {
    let m = map();
    let now = lights(&m, 64, 2.0);
    assert_eq!(now.len(), 2 + 64, "a torch's each, then the moving lights");
    assert_eq!(now, lights(&m, 64, 2.0));
    assert_ne!(now, lights(&m, 64, 2.5));
    for l in &now {
        assert!(
            (0.0..=32.0).contains(&l.position[0]) && (0.0..=28.0).contains(&l.position[2]),
            "{l:?}"
        );
        assert!((0.3..=2.4).contains(&l.position[1]), "{l:?}");
    }
    // the torches' lights come first (they cast shadows) and do not move
    assert_eq!(now[..2], lights(&m, 64, 9.0)[..2]);
    assert_eq!(now[0].position, [27.0, 1.0, 9.0]);
}

#[test]
fn a_torch_burns_and_the_fountain_sprays() {
    let rows = sprays(&map());
    assert_eq!(rows.len(), 3);
    // fire rises (gravity below 0), water falls
    assert!(rows[0][7] < 0.0 && rows[1][7] < 0.0 && rows[2][7] > 0.0);
    assert_eq!(&rows[2][..3], &[7.0, 0.6, 21.0]);
}
