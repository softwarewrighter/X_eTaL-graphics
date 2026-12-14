//! Opening the demo's window and GPU, and what the demo says about
//! them: the banner, and the JSON report on exit.

use std::path::Path;
use std::sync::Arc;

use graphics_core::Error;
use graphics_metrics::{Report, RunContext, RunReportJson};
use graphics_wgpu::{Gpu, Renderer, WindowSurface};
use winit::event_loop::ActiveEventLoop;

use crate::DemoOptions;
use crate::app::State;
use crate::platform;

pub(crate) fn open(event_loop: &ActiveEventLoop, options: &DemoOptions) -> Result<State, Error> {
    let title = format!("xetal-gfx: {}", options.scene);
    let window = event_loop
        .create_window(platform::window_attributes(&title))
        .map_err(|e| Error::Gpu(format!("cannot open a window: {e}")))?;
    let window = Arc::new(window);
    let display = Box::new(event_loop.owned_display_handle());
    let (gpu, surface) = pollster::block_on(Gpu::with_surface(
        options.backend,
        Some(display),
        window.clone(),
    ))?;
    let size = window.inner_size();
    let surface = WindowSurface::new(&gpu, surface, size.width, size.height, options.vsync)?;
    if options.capture.is_some() && !surface.can_capture() {
        return Err(Error::Gpu(format!(
            "--capture: this {} window surface ({:?}) cannot be copied",
            gpu.backend(),
            surface.format()
        )));
    }
    let renderer = Renderer::new(&gpu, surface.format());
    Ok(State {
        window,
        gpu,
        surface,
        renderer,
    })
}

pub(crate) fn banner(options: &DemoOptions, s: &State) -> String {
    let size = s.window.inner_size();
    format!(
        "{} on {} ({}, driver {}), vsync {}, {}x{} {:?}; {}",
        options.scene,
        s.gpu.backend(),
        s.gpu.adapter_name(),
        driver_or_unreported(s.gpu.driver()),
        if options.vsync { "on" } else { "off" },
        size.width,
        size.height,
        s.surface.format(),
        how_to_quit(options.scene)
    )
}

/// What the banner says about keys: a first-person scene's controls,
/// or how to quit.
fn how_to_quit(scene: graphics_wgpu::Scene) -> &'static str {
    if scene == graphics_wgpu::Scene::Instancing {
        return "1 to 4: 100, 1000, 10000 or 100000 cubes; m: every row a frame or a tenth; \
                Escape or close the window to quit";
    }
    if scene == graphics_wgpu::Scene::Rooms {
        return "1 to 4: 16, 64, 256 or 1024 moving lights; h: shadows; f: finishing; WASD or arrows move, \
                the mouse looks; click to grab the cursor, Escape releases it, Escape again quits";
    }
    match scene.start() {
        Some(_) => {
            "WASD or arrows move, Space and Shift rise and sink, the mouse looks; \
             click to grab the cursor, Escape releases it, Escape again quits"
        }
        None => "Escape or close the window to quit",
    }
}

/// Write the run's report as JSON (schema 1); an error if nothing was drawn.
pub(crate) fn write_json(
    path: &Path,
    options: &DemoOptions,
    s: &State,
    report: Option<Report>,
) -> Result<(), Error> {
    let report = report.ok_or_else(|| {
        Error::Gpu(format!(
            "no frames drawn, so no metrics to write to {}",
            path.display()
        ))
    })?;
    let size = s.window.inner_size();
    let context = RunContext {
        scene: options.scene.to_string(),
        backend: s.gpu.backend().to_string(),
        adapter: s.gpu.adapter_name(),
        driver: s.gpu.driver(),
        vsync: options.vsync,
        width: size.width,
        height: size.height,
    };
    let json = serde_json::to_string_pretty(&RunReportJson::new(context, report))
        .map_err(|e| Error::Gpu(format!("metrics JSON: {e}")))?;
    std::fs::write(path, json + "\n")
        .map_err(|e| Error::Gpu(format!("cannot write {}: {e}", path.display())))?;
    println!("metrics written to {}", path.display());
    Ok(())
}

/// Metal's wgpu backend does not name its driver.
fn driver_or_unreported(driver: String) -> String {
    if driver.is_empty() {
        "not reported".into()
    } else {
        driver
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_person_scenes_list_their_controls() {
        use graphics_wgpu::Scene;
        assert!(how_to_quit(Scene::Maze).contains("WASD"));
        assert!(how_to_quit(Scene::Walk).contains("WASD"));
        assert!(!how_to_quit(Scene::Cube).contains("WASD"));
        assert!(how_to_quit(Scene::Instancing).contains("1 to 4"));
        assert!(how_to_quit(Scene::Rooms).contains("moving lights"));
    }

    #[test]
    fn an_unnamed_driver_says_so() {
        assert_eq!(driver_or_unreported(String::new()), "not reported");
        assert_eq!(driver_or_unreported("MoltenVK".into()), "MoltenVK");
    }
}
