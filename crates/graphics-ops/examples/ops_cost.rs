//! What the operations cost in Rust, with no bridge: the same calls
//! demos/bridge-cost.xtl makes from X_eTaL, timed here, so the bridge's
//! share is the difference. Run: just bridge-cost (or cargo run
//! --release -p graphics-ops --example ops_cost).

use std::time::Instant;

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
    Ok(())
}
