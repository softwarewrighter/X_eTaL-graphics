//! `xetal-gfx demo SCENE`: a scene in a window, redrawn continuously,
//! with frame timing and renderer counters printed once a second and
//! summarized on exit (optionally as JSON for the bench tooling).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use graphics_core::{Backend, Error};
use graphics_image::save_png;
use graphics_metrics::{FrameClock, Report, RunContext, RunReportJson};
use graphics_wgpu::{Frame, Gpu, Renderer, Scene, SceneParams, WindowSurface};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::platform;

/// How long to wait before trying again while the window is hidden.
const HIDDEN_RETRY: Duration = Duration::from_millis(100);
/// How long to draw before capturing a frame (`--capture`).
const CAPTURE_AFTER: Duration = Duration::from_secs(1);
/// How fast the cube turns.
const DEGREES_PER_SECOND: f32 = 45.0;

/// What to show and how.
#[derive(Clone, Debug)]
pub struct DemoOptions {
    pub backend: Backend,
    pub scene: Scene,
    pub vsync: bool,
    /// Quit by itself after this long (for measurements and recordings).
    pub seconds: Option<f64>,
    /// Save one presented frame here, after a second of drawing.
    pub capture: Option<PathBuf>,
    /// Write the run's report here as JSON when the demo quits.
    pub json_metrics: Option<PathBuf>,
}

/// Open the window and run until it is closed, Escape is pressed or
/// `seconds` pass.
pub fn run(options: DemoOptions) -> Result<(), Error> {
    let event_loop = platform::event_loop()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        options,
        state: None,
        error: None,
        clock: FrameClock::new(Instant::now()),
        paused_until: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| Error::Gpu(format!("event loop: {e}")))?;
    if let Some(e) = app.error {
        return Err(e);
    }
    let report = app.clock.run_report();
    match &report {
        Some(r) => println!("summary: {r}"),
        None => println!("summary: no frames drawn"),
    }
    match (&app.options.json_metrics, &app.state) {
        (Some(path), Some(state)) => write_json(path, &app.options, state, report),
        _ => Ok(()),
    }
}

struct App {
    options: DemoOptions,
    state: Option<State>,
    error: Option<Error>,
    clock: FrameClock,
    /// While hidden: when to try drawing again.
    paused_until: Option<Instant>,
}

struct State {
    window: Arc<Window>,
    gpu: Gpu,
    surface: WindowSurface,
    renderer: Renderer,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        match open(event_loop, &self.options) {
            Ok(state) => {
                println!("{}", banner(&self.options, &state));
                self.clock = FrameClock::new(Instant::now());
                self.state = Some(state);
            }
            Err(e) => self.fail(event_loop, e),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } if is_escape(&event) => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(s) = &mut self.state {
                    s.surface.resize(&s.gpu, size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let limit = self.options.seconds.map(Duration::from_secs_f64);
        if limit.is_some_and(|l| self.clock.elapsed(now) >= l) {
            event_loop.exit();
            return;
        }
        match self.paused_until {
            Some(until) if until > now => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(until))
            }
            _ => {
                event_loop.set_control_flow(ControlFlow::Poll);
                if let Some(s) = &self.state {
                    s.window.request_redraw();
                }
            }
        }
    }
}

impl App {
    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let elapsed = self.clock.elapsed(Instant::now());
        let capture = self.options.capture.is_some() && elapsed >= CAPTURE_AFTER;
        let params = SceneParams {
            angle_deg: elapsed.as_secs_f32() * DEGREES_PER_SECOND,
        };
        let Some(s) = &mut self.state else { return };
        let frame = s.surface.frame(&s.gpu);
        pause(&mut self.paused_until, matches!(frame, Frame::Hidden));
        let frame = match frame {
            Frame::Ready(frame) => frame,
            Frame::Skip | Frame::Hidden => return,
            Frame::Lost => {
                if let Err(e) = s.surface.recreate(&s.gpu, s.window.clone()) {
                    self.fail(event_loop, e);
                }
                return;
            }
        };
        let scene = (self.options.scene, params);
        let drawn = s
            .renderer
            .present(&s.gpu, scene, (frame, s.surface.depth()), capture);
        let counters = match drawn.and_then(|(counters, image)| {
            self.save_capture(image)?;
            Ok(counters)
        }) {
            Ok(counters) => counters,
            Err(e) => return self.fail(event_loop, e),
        };
        if let Some(second) = self.clock.tick(Instant::now(), counters) {
            println!("{second}");
        }
    }

    /// Save a captured frame (once) to the `--capture` path.
    fn save_capture(&mut self, image: Option<graphics_image::Rgba8>) -> Result<(), Error> {
        let Some((image, path)) = with_capture_path(image, &mut self.options.capture) else {
            return Ok(());
        };
        save_png(&image, &path).map_err(Error::Gpu)?;
        println!(
            "captured {} ({}, the presented frame)",
            path.display(),
            image.size
        );
        Ok(())
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, e: Error) {
        self.error = Some(e);
        event_loop.exit();
    }
}

fn open(event_loop: &ActiveEventLoop, options: &DemoOptions) -> Result<State, Error> {
    let title = format!("xetal-gfx: {}", options.scene);
    let window = event_loop
        .create_window(platform::window_attributes(&title))
        .map_err(|e| Error::Gpu(format!("cannot open a window: {e}")))?;
    let window = Arc::new(window);
    let display = Box::new(event_loop.owned_display_handle());
    let (gpu, surface) = Gpu::with_surface(options.backend, display, window.clone())?;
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

fn banner(options: &DemoOptions, s: &State) -> String {
    let size = s.window.inner_size();
    format!(
        "{} on {} ({}, driver {}), vsync {}, {}x{} {:?}; Escape or close the window to quit",
        options.scene,
        s.gpu.backend(),
        s.gpu.adapter_name(),
        driver_or_unreported(s.gpu.driver()),
        if options.vsync { "on" } else { "off" },
        size.width,
        size.height,
        s.surface.format()
    )
}

/// Write the run's report as JSON (schema 1); an error if nothing was drawn.
fn write_json(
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

/// Pause drawing while hidden, saying so once when it starts and ends.
fn pause(paused_until: &mut Option<Instant>, hidden: bool) {
    match (hidden, paused_until.is_some()) {
        (true, false) => {
            println!("window hidden (minimized, covered or screen locked): drawing paused")
        }
        (false, true) => println!("window visible: drawing resumed"),
        _ => {}
    }
    *paused_until = hidden.then(|| Instant::now() + HIDDEN_RETRY);
}

/// The image and where to save it, taking the path only when there is
/// an image: frames before the capture have none and must leave the
/// path for the one that does.
fn with_capture_path<T>(image: Option<T>, path: &mut Option<PathBuf>) -> Option<(T, PathBuf)> {
    let image = image?;
    Some((image, path.take()?))
}

/// Metal's wgpu backend does not name its driver.
fn driver_or_unreported(driver: String) -> String {
    if driver.is_empty() {
        "not reported".into()
    } else {
        driver
    }
}

fn is_escape(event: &KeyEvent) -> bool {
    event.state == ElementState::Pressed && event.logical_key == Key::Named(NamedKey::Escape)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unnamed_driver_says_so() {
        assert_eq!(driver_or_unreported(String::new()), "not reported");
        assert_eq!(driver_or_unreported("MoltenVK".into()), "MoltenVK");
    }

    #[test]
    fn frames_without_an_image_keep_the_capture_path() {
        let mut path = Some(PathBuf::from("out.png"));
        assert_eq!(with_capture_path(None::<u8>, &mut path), None);
        assert!(path.is_some(), "a frame with no image took the path");
        let got = with_capture_path(Some(7u8), &mut path);
        assert_eq!(got, Some((7, PathBuf::from("out.png"))));
        assert_eq!(
            with_capture_path(Some(8u8), &mut path),
            None,
            "captured twice"
        );
    }
}
