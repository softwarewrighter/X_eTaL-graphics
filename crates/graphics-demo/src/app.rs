//! `xetal-gfx demo SCENE`: a scene in a window, redrawn continuously,
//! with frame timing and renderer counters printed once a second and
//! summarized on exit (optionally as JSON for the bench tooling).

use std::path::PathBuf;
use std::sync::Arc;
use web_time::{Duration, Instant};

use graphics_core::{Backend, Error};
use graphics_math::{FirstPerson, Grid};
use graphics_metrics::FrameClock;
use graphics_wgpu::{FieldParams, Filter, Gpu, Renderer, RoomsParams, Scene, WindowSurface};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

use crate::input::Controls;
use crate::{frame, platform, window};

/// How long to wait before trying again while the window is hidden.
pub(crate) const HIDDEN_RETRY: Duration = Duration::from_millis(100);
/// How long to draw before capturing a frame (`--capture`).
pub(crate) const CAPTURE_AFTER: Duration = Duration::from_secs(1);
/// How fast the cube turns.
pub(crate) const DEGREES_PER_SECOND: f32 = 45.0;

/// What to show and how.
#[derive(Clone, Debug)]
pub struct DemoOptions {
    pub backend: Backend,
    pub scene: Scene,
    /// How textures are sampled.
    pub filter: Filter,
    pub vsync: bool,
    /// Quit by itself after this long (for measurements and recordings).
    pub seconds: Option<f64>,
    /// Save one presented frame here, after a second of drawing.
    pub capture: Option<PathBuf>,
    /// Write the run's report here as JSON when the demo quits.
    pub json_metrics: Option<PathBuf>,
    /// The instancing field at the start: its count and rows sent.
    pub field: FieldParams,
}

/// Open the window and run until it is closed, Escape is pressed or
/// `seconds` pass.
pub fn run(options: DemoOptions) -> Result<(), Error> {
    let event_loop = platform::event_loop()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        state: None,
        error: None,
        clock: FrameClock::new(Instant::now()),
        paused_until: None,
        controls: Controls::default(),
        camera: options.scene.start().unwrap_or_default(),
        level: options.scene.level().map(|level| level.grid),
        last_frame: None,
        field: options.field,
        rooms: RoomsParams::default(),
        frames: 0,
        options,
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
        (Some(path), Some(state)) => window::write_json(path, &app.options, state, report),
        _ => Ok(()),
    }
}

pub(crate) struct App {
    pub(crate) options: DemoOptions,
    pub(crate) state: Option<State>,
    pub(crate) error: Option<Error>,
    pub(crate) clock: FrameClock,
    /// While hidden: when to try drawing again.
    pub(crate) paused_until: Option<Instant>,
    /// The walk scene: keys and mouse, the camera, the last frame's time.
    pub(crate) controls: Controls,
    pub(crate) camera: FirstPerson,
    /// The grid whose walls stop the camera (the maze).
    pub(crate) level: Option<Grid>,
    pub(crate) last_frame: Option<Instant>,
    /// The instancing scene's field, the rooms scene's lights, and
    /// frames drawn.
    pub(crate) field: FieldParams,
    pub(crate) rooms: RoomsParams,
    pub(crate) frames: u64,
}

pub(crate) struct State {
    pub(crate) window: Arc<Window>,
    pub(crate) gpu: Gpu,
    pub(crate) surface: WindowSurface,
    pub(crate) renderer: Renderer,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        match window::open(event_loop, &self.options) {
            Ok(state) => {
                println!("{}", window::banner(&self.options, &state));
                self.clock = FrameClock::new(Instant::now());
                self.state = Some(state);
                self.grab(true);
            }
            Err(e) => self.fail(event_loop, e),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } if frame::is_escape(&event) => {
                self.escape(event_loop)
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.walk_key(&event);
                self.field_key(&event);
                self.rooms_key(&event);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            } => self.grab(true),
            WindowEvent::Focused(false) => self.grab(false),
            WindowEvent::Resized(size) => {
                if let Some(s) = &mut self.state {
                    s.surface.resize(&s.gpu, size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            self.controls.mouse(dx, dy);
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
