//! Misuse is an error with a message, never a crash: bad arrays, ids
//! of the wrong kind, released ids.

mod common;

use common::graphics;

#[test]
fn bad_arrays_are_refused_with_a_message() {
    let Some(mut g) = graphics() else { return };
    let err = |r: Result<i64, String>| r.unwrap_err();
    assert_eq!(
        err(g.flat_create(&[0.0; 7])),
        "flat vertices: 7 Floats is not a whole number of triangles (5 a vertex, 15 a triangle)"
    );
    assert_eq!(
        err(g.mesh_create(&[0.0; 24], &[0, 1, 2])),
        "mesh indices: 2 vertices, index 2 is out of range"
    );
    assert_eq!(
        err(g.mesh_create(&[0.0; 25], &[0])),
        "mesh vertices: 25 Floats is not a whole number of vertices (12 a vertex)"
    );
    assert_eq!(
        err(g.grid_create(2, 1, &[0, 9], &[1.0, 1.0])),
        "cell code 9: 0 is open, 1 to 4 a wall material"
    );
    assert_eq!(
        err(g.grid_create(2, 1, &[0, 1], &[1.0, 2.0])),
        "cell light 2: each must be from 0 to 1"
    );
    assert_eq!(
        err(g.sprites_create(&[1.0, 2.0, 7.0])),
        "sprite kind 7: 0 is a lamp, 1 a barrel, 2 a plant"
    );
    let most = err(g.target_create(0, 10));
    assert!(
        most.starts_with("target size 0x10: both must be at least 1 (at most "),
        "{most}"
    );
}

#[test]
fn ids_are_checked_on_every_use() {
    let Some(mut g) = graphics() else { return };
    let target = g.target_create(8, 8).unwrap();
    let camera = g.camera_create().unwrap();
    assert_eq!(
        g.scene_render(camera, 0, &[]).unwrap_err(),
        format!("id {camera} is a camera, not a window")
    );
    assert_eq!(
        g.scene_render(target, 0, &[target]).unwrap_err(),
        format!("id {target} is a window, which cannot be drawn")
    );
    let cube = g.mesh_create(&[0.0; 36], &[0, 1, 2]).unwrap();
    assert_eq!(
        g.scene_render(target, 0, &[cube]).unwrap_err(),
        "a lit mesh needs a camera (camera id 0 is none)"
    );
    g.release(camera).unwrap();
    assert_eq!(
        g.camera_orbit(camera, 1.0).unwrap_err(),
        format!("camera id {camera} was released")
    );
    assert_eq!(g.release(5).unwrap_err(), "5 is not a graphics id");
}

#[test]
fn metrics_count_frames_draws_and_live_resources() {
    let Some(mut g) = graphics() else { return };
    let target = g.target_create(8, 8).unwrap();
    let flat = g.flat_create(&[0.0; 15]).unwrap();
    g.scene_render(target, 0, &[flat, flat]).unwrap();
    let m = g.metrics();
    assert_eq!((m.frames, m.draw_calls, m.live), (1, 2, 2));
    g.release(flat).unwrap();
    assert_eq!(g.metrics().live, 1);
    assert!(g.capabilities().iter().all(|c| !c.is_empty()));
}

#[test]
fn bad_instances_are_refused_with_a_message() {
    let Some(mut g) = graphics() else { return };
    #[rustfmt::skip]
    let flat = g.flat_create(&[
        0.0, 0.7, 1.0, 0.0, 0.0,
        -0.7, -0.6, 0.0, 1.0, 0.0,
        0.7, -0.6, 0.0, 0.0, 1.0,
    ]).unwrap();
    let mut vertex = [0.0; 12];
    vertex[6..9].copy_from_slice(&[1.0, 1.0, 1.0]);
    let lit = g.mesh_create(&vertex.repeat(3), &[0, 1, 2]).unwrap();
    let camera = g.camera_create().unwrap();
    let row = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    assert_eq!(
        g.instances_create(flat, &row).unwrap_err(),
        format!("mesh {flat} is flat: instances need a lit mesh")
    );
    assert_eq!(
        g.instances_create(camera, &row).unwrap_err(),
        format!("id {camera} is a camera, not a mesh")
    );
    assert_eq!(
        g.instances_create(lit, &row[..7]).unwrap_err(),
        "instances: 7 Floats is not a whole number of rows (8 a row: x y z yaw scale r g b)"
    );
    let field = g.instances_create(lit, &row.repeat(2)).unwrap();
    assert_eq!(
        g.instances_set(field, 1, &row.repeat(2)).unwrap_err(),
        "instance rows 1 to 2: there are 2 (rows 0 to 1)"
    );
    assert_eq!(
        g.instances_set(lit, 0, &row).unwrap_err(),
        format!("id {lit} is a mesh, not a set of instances")
    );
}
