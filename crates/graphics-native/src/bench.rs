//! `xetal-gfx bench`: the cases run, each line printed as it comes,
//! the whole written as JSON.

use std::path::Path;

use graphics_bench::{BenchOptions, Environment, Mode, Setup, bench};
use graphics_core::{Backend, Error};
use graphics_wgpu::Gpu;

use crate::cli::{BenchArgs, BenchMode, Shared};

/// The commit xetal-gfx was built from (build.rs).
const COMMIT: &str = env!("GIT_HASH");

/// Run `xetal-gfx bench` on `backend` as `a` says.
pub fn run(backend: Backend, a: BenchArgs) -> Result<(), Error> {
    let shared = shared(a.screen_shared);
    if a.environment {
        let gpu = Gpu::new(backend)?;
        let setup = Setup {
            mode: "offscreen".to_string(),
            size: a.size,
            vsync: false,
            screen_shared: shared,
            runner: "x_etal".to_string(),
            commit: COMMIT.to_string(),
        };
        println!("{}", to_json(&Environment::of(&gpu, setup))?);
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(|e| Error::Gpu(format!("xetal-gfx itself: {e}")))?;
    let options = BenchOptions {
        backend,
        mode: match a.mode {
            BenchMode::Offscreen => Mode::Offscreen,
            BenchMode::Window => Mode::Window,
        },
        size: a.size,
        frames: a.frames,
        seconds: a.seconds,
        only: a.only,
        screen_shared: shared,
        commit: COMMIT.to_string(),
        exe,
    };
    let file = bench(&options, |r| println!("{}", r.line()))?;
    let e = &file.environment;
    println!(
        "on {} ({} {}), {} {} {}x{}, {} samples, screen shared: {}",
        e.host, e.gpu, e.driver, e.backend, e.mode, e.width, e.height, e.samples, e.screen_shared
    );
    match a.out {
        Some(out) => write(&out, &to_json(&file)?),
        None => Ok(()),
    }
}

fn shared(s: Shared) -> String {
    match s {
        Shared::Yes => "yes",
        Shared::No => "no",
        Shared::Unknown => "unknown",
    }
    .to_string()
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, Error> {
    serde_json::to_string_pretty(value).map_err(|e| Error::Gpu(format!("bench JSON: {e}")))
}

fn write(out: &Path, json: &str) -> Result<(), Error> {
    let fail = |e: std::io::Error| Error::Gpu(format!("cannot write {}: {e}", out.display()));
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    std::fs::write(out, format!("{json}\n")).map_err(fail)?;
    println!("wrote {}", out.display());
    Ok(())
}
