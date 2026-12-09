//! A window on the main thread: its surface made there, and what it
//! hears turned into the events its program reads (`close`, `key
//! NAME`, `click left|right X Y`, `resize W H`) and the controls it
//! polls (graphics-ops' Controls). The names are scene's
//! (X_eTaL-extensions), so a program moves between the two packages
//! unchanged.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use graphics_ops::Controls;
use xetal_ext_ui::winit::event::{ElementState, MouseButton, WindowEvent};
use xetal_ext_ui::winit::keyboard::{Key, NamedKey};
use xetal_ext_ui::winit::window::Window;
use xetal_ext_ui::{Events, Surface};

/// What a window and its program share: the events, the controls, and
/// a new size (pixels) the program has not drawn at yet.
#[derive(Clone, Default)]
pub struct Shared {
    pub events: Events,
    pub controls: Arc<Controls>,
    pub resized: Arc<Mutex<Option<(u32, u32)>>>,
}

impl Shared {
    /// The new size, if the window changed size since last asked.
    pub fn take_resized(&self) -> Option<(u32, u32)> {
        let mut r = self.resized.lock().unwrap_or_else(PoisonError::into_inner);
        r.take()
    }
}

/// What the main thread hands back: the surface, the window's size in
/// pixels, and its display's refresh rate (millihertz) if known.
pub type Made = (wgpu::Surface<'static>, (u32, u32), Option<u32>);

/// A key's name as programs see it (`Space`, `ArrowLeft`, `q`).
pub fn key_name(k: &Key) -> Option<String> {
    match k {
        Key::Named(NamedKey::Space) => Some("Space".into()),
        Key::Named(n) => Some(format!("{n:?}")),
        Key::Character(c) => Some(c.to_string()),
        _ => None,
    }
}

/// On the main thread: the window's surface (sent back on `made`), and
/// its pane.
pub fn make(
    window: Arc<Window>,
    instance: &wgpu::Instance,
    shared: Shared,
    made: &Sender<Made>,
) -> Result<Box<dyn Surface>, String> {
    let surface = instance
        .create_surface(window.clone())
        .map_err(|e| format!("cannot make the window's surface: {e}"))?;
    let size = window.inner_size();
    let refresh = window
        .current_monitor()
        .and_then(|m| m.refresh_rate_millihertz());
    made.send((surface, (size.width, size.height), refresh))
        .map_err(|e| e.to_string())?;
    Ok(Box::new(Pane {
        window,
        shared,
        cursor: (0.0, 0.0),
        pressed: [None, None],
    }))
}

/// A graphics window's main-thread side.
struct Pane {
    /// Its scale (points to pixels); kept, too, so the window closes
    /// here, on the main thread, when the pane is dropped.
    window: Arc<Window>,
    shared: Shared,
    cursor: (f64, f64),
    /// Where each button (left, right) went down, telling a click
    /// from a drag.
    pressed: [Option<(f64, f64)>; 2],
}

impl Pane {
    /// A button pressed or let go: a press and release within 5
    /// points is a click, where it was, in logical pixels.
    fn button(&mut self, state: ElementState, button: MouseButton) {
        let (k, name) = match button {
            MouseButton::Left => (0, "left"),
            MouseButton::Right => (1, "right"),
            _ => return,
        };
        if state == ElementState::Pressed {
            self.pressed[k] = Some(self.cursor);
        } else if let Some(p) = self.pressed[k].take() {
            let f = self.window.scale_factor();
            let (x, y) = (self.cursor.0 / f, self.cursor.1 / f);
            if (x - p.0 / f).hypot(y - p.1 / f) < 5.0 {
                let (x, y) = (x.round(), y.round());
                self.shared.events.push(format!("click {name} {x} {y}"));
            }
        }
    }

    /// The pointer moved: with the left button down, a drag.
    fn moved(&mut self, (x, y): (f64, f64)) {
        if self.pressed[0].is_some() {
            self.shared
                .controls
                .drag(x - self.cursor.0, y - self.cursor.1);
        }
        self.cursor = (x, y);
    }
}

impl Surface for Pane {
    fn event(&mut self, event: &WindowEvent) {
        let shared = &self.shared;
        match event {
            WindowEvent::CloseRequested => shared.events.push("close"),
            WindowEvent::KeyboardInput { event, .. } => {
                let Some(k) = key_name(&event.logical_key) else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                if down && !event.repeat {
                    shared.events.push(format!("key {k}"));
                }
                shared.controls.key(&k, down);
            }
            // keys let go while the window was in the background
            WindowEvent::Focused(false) => shared.controls.clear(),
            WindowEvent::MouseInput { state, button, .. } => self.button(*state, *button),
            WindowEvent::CursorMoved { position, .. } => self.moved((position.x, position.y)),
            WindowEvent::Resized(size) => {
                let (w, h) = (size.width, size.height);
                *shared
                    .resized
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some((w, h));
                shared.events.push(format!("resize {w} {h}"));
            }
            _ => {}
        }
    }

    fn as_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
