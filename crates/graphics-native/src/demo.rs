//! `xetal-gfx demo SCENE`: a scene in a window, redrawn continuously,
//! with frame timing printed once a second and summarized on exit.

use std::sync::Arc;
use std::time::{Duration, Instant};

use graphics_core::{Backend, Error};
use graphics_metrics::FrameClock;
use graphics_wgpu::{Frame, Gpu, Renderer, Scene, WindowSurface};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};

/// How long to wait before trying again while the window is hidden.
const HIDDEN_RETRY: Duration = Duration::from_millis(100);
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::platform;

/// What to show and how.
#[derive(Clone, Copy, Debug)]
pub struct DemoOptions {
    pub backend: Backend,
    pub scene: Scene,
    pub vsync: bool,
    /// Quit by itself after this long (for measurements and recordings).
    pub seconds: Option<f64>,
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
    match app.clock.run_summary() {
        Some(summary) => println!("summary: {summary}"),
        None => println!("summary: no frames drawn"),
    }
    app.error.map_or(Ok(()), Err)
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
        let Some(s) = &mut self.state else { return };
        let frame = s.surface.frame(&s.gpu);
        pause(&mut self.paused_until, matches!(frame, Frame::Hidden));
        match frame {
            Frame::Ready(frame) => s.renderer.present(&s.gpu, self.options.scene, frame),
            Frame::Skip | Frame::Hidden => return,
            Frame::Lost => {
                if let Err(e) = s.surface.recreate(&s.gpu, s.window.clone()) {
                    self.fail(event_loop, e);
                }
                return;
            }
        }
        if let Some(second) = self.clock.tick(Instant::now()) {
            println!("{second}");
        }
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
        "{} on {} ({}), vsync {}, {}x{} {:?}; Escape or close the window to quit",
        options.scene,
        s.gpu.backend(),
        s.gpu.adapter_name(),
        if options.vsync { "on" } else { "off" },
        size.width,
        size.height,
        s.surface.format()
    )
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

fn is_escape(event: &KeyEvent) -> bool {
    event.state == ElementState::Pressed && event.logical_key == Key::Named(NamedKey::Escape)
}
