//! Windows: a target shown in a native window, the window served by
//! the host's main thread (xetal-ext-ui), the frames drawn and
//! presented on the program's thread. Pacing: `next` returns `frame`
//! on a steady cadence at the monitor's refresh rate (60 Hz when it
//! does not say), and presenting waits for vsync, so a program that
//! draws on every `frame` runs at the display's rate without holding
//! the main thread. With XETAL_HEADLESS=1 no window opens: the target
//! alone, and the events in XETAL_EVENTS.

use std::collections::HashMap;
use std::sync::mpsc::channel;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use xetal_ext_sdk::{Array, ArrayData, OwnedError, Value, text};
use xetal_ext_ui::winit::dpi::LogicalSize;
use xetal_ext_ui::winit::window::{Window, WindowId};
use xetal_ext_ui::{headless, hosted, on_main, scripted};

use crate::input::{Made, Shared, make};
use crate::state::{floats, id, whole, with};

/// The program's side of a window.
struct Win {
    window: Option<WindowId>,
    shared: Shared,
    tick: Duration,
    /// When the last `frame` was due.
    last: Instant,
    /// The window's number (1, 2, ...) and frames drawn, naming saved
    /// frames.
    order: usize,
    shown: u64,
}

fn windows() -> MutexGuard<'static, HashMap<i64, Win>> {
    static W: OnceLock<Mutex<HashMap<i64, Win>>> = OnceLock::new();
    let w = W.get_or_init(Default::default);
    w.lock().unwrap_or_else(PoisonError::into_inner)
}

/// title window width height: a window that size (points) showing a
/// target; the target's id.
pub(crate) fn window(args: &[Value]) -> Result<Value, OwnedError> {
    let title = text(&args[0])?;
    let size = floats(&args[1])?;
    let &[w, h] = size.as_slice() else {
        return Err(OwnedError::invalid_argument("window size is width height"));
    };
    let size = (whole(w, "a width")?, whole(h, "a height")?);
    let target = with(|g| g.target_create(size.0, size.1))?;
    let (window, shared, refresh) = if headless() {
        let events = scripted();
        let shared = Shared {
            events,
            ..Shared::default()
        };
        (None, shared, None)
    } else {
        let shared = Shared::default();
        let opened = open(title, size, target, shared.clone());
        let (window, refresh) = opened.inspect_err(|_| {
            let _ = with(|g| g.release(target));
        })?;
        (Some(window), shared, refresh)
    };
    let tick = Duration::from_secs_f64(1000.0 / f64::from(refresh.unwrap_or(60_000).max(1)));
    let mut all = windows();
    let order = all.values().map(|w| w.order).max().unwrap_or(0) + 1;
    let last = Instant::now();
    let win = Win {
        window,
        shared,
        tick,
        last,
        order,
        shown: 0,
    };
    all.insert(target, win);
    Ok(Value::Int(target))
}

/// The window itself, on the main thread, its surface attached to
/// `target`; its id and refresh rate.
fn open(
    title: String,
    (w, h): (i64, i64),
    target: i64,
    shared: Shared,
) -> Result<(WindowId, Option<u32>), OwnedError> {
    if !hosted() {
        return Err(OwnedError::failure(
            "windows need a host serving the main thread with graphics linked in \
             (xetal-xg), or XETAL_HEADLESS=1",
        ));
    }
    let instance = with(|g| Ok(g.instance()))?;
    let (made, rx) = channel::<Made>();
    let window = on_main(move |ui| {
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(LogicalSize::new(w as f64, h as f64));
        ui.open(attributes, |window| make(window, &instance, shared, &made))
    })
    .and_then(|opened| opened)
    .map_err(OwnedError::failure)?;
    let (surface, pixels, refresh) = rx.recv().map_err(|e| OwnedError::failure(e.to_string()))?;
    let attached = with(|g| {
        g.window_attach(target, surface, pixels, true)?;
        g.window_resize(target, pixels)
    });
    if attached.is_err() {
        let _ = on_main(move |ui| ui.close(window));
    }
    attached.map(|()| (window, refresh))
}

/// window next: the next event (`frame`, `key NAME`, `click left|right
/// X Y`, `resize W H`, `close`), waiting at most until the next frame.
pub(crate) fn next(args: &[Value]) -> Result<Value, OwnedError> {
    let target = id(&args[0])?;
    let (shared, due) = windows()
        .get(&target)
        .map(|w| (w.shared.clone(), w.last + w.tick))
        .ok_or_else(|| OwnedError::invalid_argument(format!("{target} is not an open window")))?;
    let event = shared
        .events
        .next(due.saturating_duration_since(Instant::now()));
    shared.controls.script(&event);
    if event == "frame"
        && let Some(w) = windows().get_mut(&target)
    {
        // a steady cadence: the next frame one tick after this one was
        // due, or a tick from now when the program fell behind
        let now = Instant::now();
        w.last = if now.duration_since(due) < w.tick {
            due
        } else {
            now
        };
    }
    Ok(Value::Text(event))
}

/// window controls: the mouse dragged since last asked (x y pixels),
/// then 1 or 0 for each key held: w a s d space shift, the arrows.
pub(crate) fn controls(args: &[Value]) -> Result<Value, OwnedError> {
    let target = id(&args[0])?;
    let controls = windows()
        .get(&target)
        .map(|w| w.shared.controls.clone())
        .ok_or_else(|| OwnedError::invalid_argument(format!("{target} is not an open window")))?;
    let array = Array::vector(ArrayData::Float(controls.take()))
        .map_err(|e| OwnedError::failure(e.to_string()))?;
    Ok(Value::Array(array))
}

/// Before `target` draws a frame: follow its window's new size, and
/// count the frame. The window's number and the frame's, if it is one.
pub(crate) fn before_frame(target: i64) -> Result<Option<(usize, u64)>, OwnedError> {
    let (resized, frame) = {
        let mut all = windows();
        let Some(w) = all.get_mut(&target) else {
            return Ok(None);
        };
        w.shown += 1;
        (w.shared.take_resized(), (w.order, w.shown))
    };
    if let Some(size) = resized {
        with(|g| g.window_resize(target, size))?;
    }
    Ok(Some(frame))
}

/// The window of a released target closes.
pub(crate) fn close(target: i64) -> Result<(), OwnedError> {
    let window = windows().remove(&target).and_then(|w| w.window);
    if let Some(window) = window {
        on_main(move |ui| ui.close(window)).map_err(OwnedError::failure)?;
    }
    Ok(())
}
