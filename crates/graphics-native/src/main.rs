//! xetal-gfx: the native command line of X_eTaL-graphics.
//! Exit codes: 0 success, 2 a backend this platform lacks (or a usage
//! error), 3 no adapter for the backend.

use std::process::ExitCode;

use std::path::Path;

use clap::Parser;
use graphics_bench::Rows;
use graphics_core::{Backend, Error, Platform};
use graphics_demo::{DemoOptions, platform};
use graphics_image::{Size, save_png};
use graphics_native::cli::{Cli, Command, Switch};
use graphics_native::{bench, info, report};
use graphics_wgpu::{FieldParams, Filter, Gpu, Scene, SceneParams};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let uses_gpu = !matches!(cli.command, Command::Backends { .. });
    let result = match cli.command {
        _ if uses_gpu && let Err(e) = platform::prepare(cli.backend) => Err(e),
        Command::Backends { all } => backends(cli.backend, all),
        Command::Info { json } => run_info(cli.backend, json),
        Command::Render {
            scene,
            angle,
            out,
            size,
            filter,
        } => run_render(cli.backend, (scene, angle, filter), &out, size),
        Command::Demo {
            scene,
            filter,
            vsync,
            seconds,
            capture,
            json_metrics,
            count,
            rows,
        } => graphics_demo::run(DemoOptions {
            backend: cli.backend,
            scene,
            filter,
            vsync: vsync == Switch::On,
            seconds,
            capture,
            json_metrics,
            field: FieldParams {
                count: count as usize,
                time: 0.0,
                tenth: (rows == Rows::Tenth).then_some(0),
            },
        }),
        Command::Bench(args) => bench::run(cli.backend, args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xetal-gfx: {e}");
            ExitCode::from(exit_code(&e))
        }
    }
}

fn backends(requested: Backend, all: bool) -> Result<(), Error> {
    if all {
        print!("{}", report::backends_all());
        return Ok(());
    }
    let platform = Platform::current();
    print!("{}", report::backends_on(platform, requested));
    platform.resolve(requested).map(|_| ())
}

fn run_info(requested: Backend, json: bool) -> Result<(), Error> {
    let report = graphics_wgpu::probe(requested)?;
    if json {
        let text = serde_json::to_string_pretty(&report).unwrap_or_default();
        println!("{text}");
    } else {
        print!("{}", info::info_text(&report));
    }
    Ok(())
}

fn run_render(
    requested: Backend,
    (scene, angle, filter): (Scene, f32, Filter),
    out: &Path,
    size: Size,
) -> Result<(), Error> {
    let gpu = Gpu::new(requested)?;
    let image = graphics_wgpu::render(
        &gpu,
        scene,
        size,
        SceneParams {
            angle_deg: angle,
            filter,
            camera: scene.start().unwrap_or_default(),
            field: Default::default(),
            rooms: Default::default(),
        },
    )?;
    save_png(&image, out).map_err(Error::Gpu)?;
    println!(
        "wrote {} ({scene}, {size}, {})",
        out.display(),
        gpu.backend()
    );
    Ok(())
}

fn exit_code(e: &Error) -> u8 {
    match e {
        Error::NoAdapter(_) => 3,
        _ => 2,
    }
}
