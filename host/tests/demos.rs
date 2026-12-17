//! The demos in demos/, run headless through xetal-xg as a person runs
//! them: what they draw offscreen and in their window matches the
//! goldens the renderer's own scenes are held to.

use std::path::{Path, PathBuf};
use std::process::Command;

use graphics_image::{Golden, Rgba8, Tolerance, load_png};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// A fresh scratch directory under the repository's work/.
fn scratch(name: &str) -> PathBuf {
    let dir = root().join("work/host-tests").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs demos/FILE (or a path from there) headless in `dir` with
/// `events`, saving window frames in dir/frames; its stdout, or None (skipped) with no adapter.
fn run_demo(file: &str, dir: &Path, events: &str) -> Option<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_xetal-xg"))
        .arg(root().join("demos").join(file))
        .current_dir(dir)
        .env("XETAL_HEADLESS", "1")
        .env("XETAL_EVENTS", events)
        .env("XETAL_FRAMES", dir.join("frames"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("adapter found") {
        eprintln!("SKIP: {}", stderr.trim());
        return None;
    }
    assert!(out.status.success(), "{file} failed: {stderr}");
    Some(String::from_utf8(out.stdout).unwrap())
}

fn check(name: &str, backend: &str, path: &Path) {
    let img: Rgba8 = load_png(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let tolerance = Tolerance {
        channel: 8,
        pixels: img.size.pixels() / 200,
    };
    Golden::new(
        root().join("tests/golden"),
        root().join("work/golden"),
        false,
    )
    .check(name, backend, &img, tolerance)
    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

#[test]
fn the_triangle_demo_draws_the_golden_offscreen_and_in_its_window() {
    let dir = scratch("01-triangle");
    let Some(out) = run_demo("01-triangle.xtl", &dir, "frame,frame,key q") else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(&lines[1..], ["frames 2", "done"], "{out}");
    check("triangle", backend, &dir.join("work/demos/01-triangle.png"));
    for n in [1, 2] {
        let frame = dir.join(format!("frames/graphics-1-{n}.png"));
        check("triangle", backend, &frame);
    }
}

#[test]
fn the_transformations_demo_turns_the_cube_and_reads_its_metrics_back() {
    let dir = scratch("02-transformations");
    let Some(out) = run_demo("02-transformations.xtl", &dir, "frame,frame,key q") else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        [
            "frames 2",
            "draw calls a frame 1.0",
            "bytes uploaded a frame 224.0",
            "done"
        ],
        "{out}"
    );
    check(
        "cube-30",
        backend,
        &dir.join("work/demos/02-transformations.png"),
    );
    let first = dir.join("frames/graphics-1-1.png");
    check("cube-30", backend, &first);
    let second = load_png(&dir.join("frames/graphics-1-2.png")).unwrap();
    assert_ne!(
        load_png(&first).unwrap().data,
        second.data,
        "the second frame turned"
    );
}

#[test]
fn the_instancing_demo_draws_the_golden_and_switches_count_and_mode() {
    let dir = scratch("03-instancing");
    let events = "frame,key m,frame,key 1,frame,key q";
    let Some(out) = run_demo("03-instancing.xtl", &dir, events) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        [
            "1000 cubes, every row a frame",
            "1000 cubes, a tenth a frame",
            "100 cubes, a tenth a frame",
            "frames 3",
            "done"
        ],
        "{out}"
    );
    check(
        "instancing-1000",
        backend,
        &dir.join("work/demos/03-instancing.png"),
    );
    let frame = |n: u32| load_png(&dir.join(format!("frames/graphics-1-{n}.png"))).unwrap();
    assert_ne!(frame(1).data, frame(2).data, "the field moved");
    assert_ne!(frame(2).data, frame(3).data, "100 cubes, not 1000");
}

#[test]
fn the_maze_demo_reads_the_level_draws_the_goldens_and_walks() {
    let dir = scratch("04-maze");
    std::os::unix::fs::symlink(root().join("levels"), dir.join("levels")).unwrap();
    // Two steps east; a drag grabbing the view (right and down); `i`; a
    // drag moving the camera (right and down).
    let events = "frame,keydown w,frame,frame,keyup w,drag 750 0,drag 0 100,frame,\
                  key i,drag 750 0,drag 0 50,frame,key q";
    let Some(out) = run_demo("04-maze.xtl", &dir, events) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..4],
        ["drag grabs the view", "drag moves the camera", "frames 5"],
        "{out}"
    );
    let pose: Vec<f64> = lines[4]
        .strip_prefix("at ")
        .expect("a pose line")
        .split(' ')
        .map(|v| v.parse().unwrap())
        .collect();
    // From the start (cell 1 1, facing east, yaw 90), two steps of 4/60
    // m east. Grabbing the view, 750 pixels right turns a quarter left
    // (0.12 degrees a pixel) and 100 down looks 12 degrees up; moving
    // the camera, 750 right turns a quarter right and 50 down looks 6
    // degrees down.
    let want = [3.0 + 2.0 * 4.0 / 60.0, 3.0, 90.0, 6.0];
    for (got, want) in pose.iter().zip(want) {
        assert!((got - want).abs() < 1e-9, "{out}");
    }
    assert_eq!(pose.len(), 4, "{out}");
    for name in ["maze-start", "maze-sprites"] {
        check(
            name,
            backend,
            &dir.join(format!("work/demos/04-{name}.png")),
        );
    }
}

#[test]
fn instances_built_in_xetal_draw_the_golden_and_move_in_part() {
    let dir = scratch("instances");
    let Some(out) = run_demo("../host/tests/instances.xtl", &dir, "") else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        ["draw calls 1", "draw calls 1", "draw calls 1", "done"],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/instances/{name}.png"));
    check("instances-100", backend, &at("field"));
    check("instances-100", backend, &at("back"));
    let moved = load_png(&at("moved")).unwrap();
    assert_ne!(
        load_png(&at("field")).unwrap().data,
        moved.data,
        "rows moved"
    );
}

#[test]
fn a_large_mesh_and_glowing_ones_built_in_xetal_draw_their_goldens() {
    let dir = scratch("sculta-asks");
    let Some(out) = run_demo("../host/tests/sculta-asks.xtl", &dir, "") else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        [
            "wall vertices 69696",
            "draw calls 1",
            "draw calls 3",
            "done"
        ],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/asks/{name}.png"));
    check("mesh-69696", backend, &at("wall"));
    check("glow-fog", backend, &at("glow"));
}

#[test]
fn boxes_with_full_transforms_built_in_xetal_draw_the_city_golden() {
    let dir = scratch("transforms");
    let Some(out) = run_demo("../host/tests/transforms.xtl", &dir, "") else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        ["draw calls 1", "draw calls 1", "done"],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/transforms/{name}.png"));
    check("transforms-city", backend, &at("city"));
    check("transforms-city", backend, &at("again"));
}

/// Runs a copy of host/tests/FILE in `dir`, opening the backend
/// XETAL_GFX_BACKEND names (as the Rust goldens take it) and reading
/// the fixtures from this repository; its stdout, or None (skipped).
fn run_copy(file: &str, dir: &Path) -> Option<String> {
    let program = std::fs::read_to_string(root().join("host/tests").join(file)).unwrap();
    let backend = std::env::var("XETAL_GFX_BACKEND").unwrap_or_else(|_| "auto".into());
    let fixtures = root().join("tests/fixtures/");
    let program = program
        .replace("gx:o_pen! \"auto\"", &format!("gx:o_pen! \"{backend}\""))
        .replace("\"tests/fixtures/", &format!("\"{}", fixtures.display()));
    std::fs::write(dir.join(file), program).unwrap();
    run_demo(dir.join(file).to_str().unwrap(), dir, "")
}

#[test]
fn the_robot_arm_built_in_xetal_draws_the_tree_goldens() {
    let dir = scratch("trees");
    // the backend XETAL_GFX_BACKEND names, as the Rust goldens take it
    let Some(out) = run_copy("trees.xtl", &dir) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        ["draw calls 2", "draw calls 2", "draw calls 2", "done"],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/trees/{name}.png"));
    check("tree-arm-rest", backend, &at("rest"));
    check("tree-arm-60", backend, &at("posed"));
    check("tree-arm-rest", backend, &at("again"));
}

#[test]
fn sculta_glbs_loaded_in_xetal_draw_the_gltf_goldens() {
    let dir = scratch("gltf");
    let Some(out) = run_copy("gltf.xtl", &dir) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        [
            "arm draw calls 7",
            "waist 3",
            "turned draw calls 7",
            "goblin draw calls 14",
            "castle draw calls 22",
            "textured draw calls 2",
            "done"
        ],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/gltf/{name}.png"));
    check("gltf-arm-rest", backend, &at("arm"));
    check("gltf-arm-turned", backend, &at("turned"));
    check("gltf-goblin", backend, &at("goblin"));
    check("gltf-castle", backend, &at("castle"));
    check("gltf-textured", backend, &at("textured"));
}

#[test]
fn skinned_glbs_loaded_in_xetal_draw_the_skinning_goldens() {
    let dir = scratch("skinning");
    let Some(out) = run_copy("skinning.xtl", &dir) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        [
            "rest draw calls 16",
            "rigid draw calls 14",
            "skinned draw calls 16",
            "tube draw calls 1",
            "done"
        ],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/skinning/{name}.png"));
    check("gltf-goblin", backend, &at("rest"));
    check("gltf-goblin-posed", backend, &at("rigid"));
    check("gltf-goblin-posed", backend, &at("skinned"));
    check("gltf-skinned-tube", backend, &at("tube"));
}

#[test]
fn the_animation_demo_poses_both_goblins_alike_offscreen_and_in_its_window() {
    let dir = scratch("08-animation");
    std::os::unix::fs::symlink(root().join("tests"), dir.join("tests")).unwrap();
    // on the backend XETAL_GFX_BACKEND names, as the Rust goldens take it
    let backend = std::env::var("XETAL_GFX_BACKEND").unwrap_or_else(|_| "auto".into());
    let program = std::fs::read_to_string(root().join("demos/08-animation.xtl"))
        .unwrap()
        .replace("gx:o_pen! \"auto\"", &format!("gx:o_pen! \"{backend}\""));
    let copy = dir.join("08-animation.xtl");
    std::fs::write(&copy, program).unwrap();
    let Some(out) = run_demo(copy.to_str().unwrap(), &dir, "frame,frame,key q") else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        ["frames 2", "draw calls a frame 30.0", "done"],
        "{out}"
    );
    check(
        "skinning-pair",
        backend,
        &dir.join("work/demos/08-animation.png"),
    );
    let first = dir.join("frames/graphics-1-1.png");
    check("skinning-pair", backend, &first);
    let second = load_png(&dir.join("frames/graphics-1-2.png")).unwrap();
    assert_ne!(
        load_png(&first).unwrap().data,
        second.data,
        "the second frame moved"
    );
}

#[test]
fn materials_set_in_xetal_draw_the_materials_goldens() {
    let dir = scratch("materials");
    let Some(out) = run_copy("materials.xtl", &dir) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..],
        ["spheres draw calls 20", "glass draw calls 3", "done"],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/materials/{name}.png"));
    check("materials-spheres", backend, &at("spheres"));
    check("materials-glass", backend, &at("glass"));
}

#[test]
fn frames_finished_in_xetal_draw_the_post_goldens() {
    let dir = scratch("post");
    let Some(out) = run_copy("post.xtl", &dir) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    // 12 spheres and the sky, then the tonemapping; one sphere, then the
    // bloom's 11 passes and the tonemapping
    assert_eq!(
        &lines[1..],
        ["sky draw calls 14", "bloom draw calls 13", "done"],
        "{out}"
    );
    let at = |name: &str| dir.join(format!("work/post/{name}.png"));
    check("materials-sky", backend, &at("sky"));
    check("post-bloom", backend, &at("bloom"));
}

#[test]
fn the_rooms_demo_draws_the_goldens_picks_lights_and_walks() {
    let dir = scratch("05-rooms");
    std::os::unix::fs::symlink(root().join("levels"), dir.join("levels")).unwrap();
    // on the backend XETAL_GFX_BACKEND names, as the Rust goldens take it
    let backend = std::env::var("XETAL_GFX_BACKEND").unwrap_or_else(|_| "auto".into());
    let program = std::fs::read_to_string(root().join("demos/05-rooms.xtl"))
        .unwrap()
        .replace("gx:o_pen! \"auto\"", &format!("gx:o_pen! \"{backend}\""));
    let copy = dir.join("05-rooms.xtl");
    std::fs::write(&copy, program).unwrap();
    // A frame; 256 moving lights; a step east; then 1,024 and a frame.
    let events = "frame,key 3,frame,keydown w,frame,keyup w,key 4,frame,key q";
    let Some(out) = run_demo(copy.to_str().unwrap(), &dir, events) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    let backend = lines[0].strip_prefix("backend ").expect("a backend line");
    assert_eq!(
        &lines[1..6],
        [
            "256 moving lights",
            "1024 moving lights",
            "frames 4",
            "lights 1024",
            "at 3.066666666666667 9.0 90.0 0.0"
        ],
        "{out}"
    );
    for name in ["start", "courtyard"] {
        let path = dir.join(format!("work/demos/05-rooms-{name}.png"));
        check(&format!("rooms-{name}"), backend, &path);
    }
}
