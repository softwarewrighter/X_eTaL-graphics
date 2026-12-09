//! What the operations cost in Rust, with no bridge: the same calls
//! demos/bridge-cost.xtl makes from X_eTaL, timed here, so the bridge's
//! share is the difference. Run: just bridge-cost (or cargo run
//! --release -p graphics-ops --example ops_cost).

use std::time::Instant;

use graphics_math::cube_mesh;
use graphics_ops::Graphics;

/// Milliseconds a call of `f`, over `n` calls.
fn per(n: u32, mut f: impl FnMut(u32)) -> f64 {
    let start = Instant::now();
    (0..n).for_each(&mut f);
    start.elapsed().as_secs_f64() * 1000.0 / f64::from(n)
}

/// Sprites x z kind, `n` of them, along a row as the X_eTaL program
/// places them.
fn places(n: usize) -> Vec<f64> {
    (0..n)
        .flat_map(|i| [1.0 + (i % 14) as f64, 3.0, 0.0])
        .collect()
}

/// A 16 by 12 grid with walls around, as the X_eTaL program makes it.
fn walls() -> Vec<i64> {
    (0..12)
        .flat_map(|z| {
            (0..16).map(move |x| i64::from(!(1..11).contains(&z) || !(1..15).contains(&x)))
        })
        .collect()
}

/// The cube as a lit mesh's arrays.
fn cube(g: &mut Graphics) -> Result<i64, String> {
    let (vertices, indices) = cube_mesh();
    let floats: Vec<f64> = vertices
        .iter()
        .flat_map(|v| {
            let at = v.position.iter().chain(&v.normal).chain(&v.color);
            let at = at.chain(&v.uv).copied().chain([v.layer as f32]);
            at.map(f64::from).collect::<Vec<_>>()
        })
        .collect();
    let indices: Vec<i64> = indices.iter().map(|&i| i64::from(i)).collect();
    g.mesh_create(&floats, &indices)
}

/// `n` instance rows (x y z yaw scale r g b) on a square field.
fn rows(n: usize) -> Vec<f64> {
    let side = (n as f64).sqrt().ceil() as usize;
    (0..n)
        .flat_map(|i| {
            let (x, z) = ((i % side) as f64, (i / side) as f64);
            [x, 0.5, -z, (i % 360) as f64, 0.8, 0.5, 0.7, 1.0]
        })
        .collect()
}

/// Sets of 1, 10,000 and 100,000 cubes: made, every row set, a tenth
/// of the rows set, and drawn; rows of 8 Floats, or with `full` of 13
/// (a quaternion and three scales in place of yaw and scale).
fn instances(g: &mut Graphics, (camera, target): (i64, i64), full: bool) -> Result<(), String> {
    let mesh = cube(g)?;
    let (width, kind) = if full {
        (13, "transforms")
    } else {
        (8, "instances")
    };
    let make = |g: &mut Graphics, rows: &[f64]| {
        if full {
            g.transforms_create(mesh, rows)
        } else {
            g.instances_create(mesh, rows)
        }
    };
    for n in [1, 10_000, 100_000] {
        let all: Vec<f64> = if full {
            rows(n)
                .chunks(8)
                .flat_map(|r| {
                    [
                        r[0], r[1], r[2], 0.0, 0.0, 0.0, 1.0, r[4], r[4], r[4], r[5], r[6], r[7],
                    ]
                })
                .collect()
        } else {
            rows(n)
        };
        let calls = if n == 1 { 500 } else { 20 };
        let made = per(calls, |_| {
            if let Ok(id) = make(g, &all) {
                let _ = g.release(id);
            }
        });
        let set = make(g, &all)?;
        let every = per(calls, |_| {
            let _ = g.instances_set(set, 0, &all);
        });
        let tenth = &all[..all.len().div_ceil(10).next_multiple_of(width)];
        let part = per(calls, |_| {
            let _ = g.instances_set(set, 0, tenth);
        });
        let draw = per(calls, |_| {
            let _ = g.scene_render(target, camera, &[set]);
        });
        println!(
            "ms with {n} {kind} ({} Floats): make {made:.3}, set all {every:.3}, set a tenth {part:.3}, draw {draw:.3}",
            width * n
        );
        g.release(set)?;
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let mut g = Graphics::open("auto").map_err(|e| e.to_string())?;
    println!("backend {}", g.backend());
    let small = per(2000, |_| {
        std::hint::black_box(g.metrics());
    });
    println!("ms a call (metrics): {small:.4}");
    let camera = g.camera_create()?;
    let eye = per(2000, |_| {
        let _ = g.camera_first_person(camera, &[3.0, 1.6, 3.0, 90.0, 0.0]);
    });
    println!("ms a call (eye): {eye:.4}");
    let grid = g.grid_create(16, 12, &walls(), &[1.0; 192])?;
    let sprites = g.sprites_create(&places(20))?;
    let target = g.target_create(320, 180)?;
    let draw = per(300, |_| {
        let _ = g.scene_render(target, camera, &[grid, sprites]);
    });
    println!("ms a draw (render): {draw:.3}");
    for n in [1, 10_000] {
        let floats = places(n);
        let calls = if n == 1 { 500 } else { 20 };
        let ms = per(calls, |_| {
            let _ = g.sprites_set(sprites, &floats);
        });
        println!("ms to place {n} sprites ({} Floats): {ms:.3}", 3 * n);
    }
    instances(&mut g, (camera, target), false)?;
    instances(&mut g, (camera, target), true)
}
