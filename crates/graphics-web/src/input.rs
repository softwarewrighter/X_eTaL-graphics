//! The page's keys and mouse, handed to the scene's `Play`: a click on
//! the canvas grabs the mouse in a first-person scene (the browser's
//! pointer lock, which Escape lets go of); where the browser will not
//! lock it, dragging on the canvas looks.

use std::cell::{Cell, RefCell};

use graphics_play::Play;
use graphics_wgpu::Scene;
use wasm_bindgen::JsCast;
use wasm_bindgen::convert::FromWasmAbi;
use wasm_bindgen::prelude::*;
use web_sys::{Event, EventTarget, HtmlCanvasElement, KeyboardEvent, MouseEvent};

use crate::dom;

thread_local! {
    /// The scene shown and what the keys and mouse have done to it.
    pub(crate) static PLAY: RefCell<Play> = RefCell::new(Play::new(Scene::Triangle));
    /// Whether a drag began on the canvas and its button is still down.
    static DRAGGING: Cell<bool> = const { Cell::new(false) };
}

/// Listen for the keys and the mouse, for as long as the page lives.
pub fn listen(canvas: &HtmlCanvasElement) -> Result<(), String> {
    let window = dom::window()?;
    let document = window.document().ok_or("no document")?;
    on(&window, "keydown", |e: KeyboardEvent| key(&e, true))?;
    on(&window, "keyup", |e: KeyboardEvent| key(&e, false))?;
    on(&window, "blur", |_: Event| {
        PLAY.with_borrow_mut(|p| p.look().grab(false))
    })?;
    let target = canvas.clone();
    on(canvas, "mousedown", move |_: MouseEvent| {
        if PLAY.with_borrow(Play::first_person) {
            DRAGGING.set(true);
            dom::lock_pointer(&target);
        }
    })?;
    on(&window, "mouseup", |_: MouseEvent| DRAGGING.set(false))?;
    let (target, doc) = (canvas.clone(), document.clone());
    on(&document, "pointerlockchange", move |_: Event| {
        let locked = doc.pointer_lock_element().is_some_and(|e| e == **target);
        PLAY.with_borrow_mut(|p| p.look().grab(locked));
    })?;
    on(&document, "mousemove", |e: MouseEvent| {
        let (dx, dy) = (e.movement_x().into(), e.movement_y().into());
        PLAY.with_borrow_mut(|p| match (p.look().grabbed(), DRAGGING.get()) {
            (true, _) => p.look().mouse(dx, dy),
            (false, true) => p.look().drag(dx, dy),
            (false, false) => {}
        });
    })
}

/// A key going down or up: the scene's if it uses it (then the browser
/// does not also scroll), saying what changed. Keys held with Command,
/// Control or Alt are the browser's.
fn key(e: &KeyboardEvent, pressed: bool) {
    if e.meta_key() || e.ctrl_key() || e.alt_key() {
        return;
    }
    // a held key repeats: a switch flips once
    let handled = match e.repeat() {
        true => PLAY.with_borrow(|p| p.first_person()).then_some(None),
        false => PLAY.with_borrow_mut(|p| p.key(&e.code(), pressed)),
    };
    if let Some(said) = handled {
        e.prevent_default();
        if let Some(said) = said {
            dom::set_text("said", &said);
        }
    }
}

/// Call `f` with each event of `kind` at `target`.
fn on<E: FromWasmAbi + 'static>(
    target: &EventTarget,
    kind: &str,
    f: impl FnMut(E) + 'static,
) -> Result<(), String> {
    let f = Closure::<dyn FnMut(E)>::new(f);
    target
        .add_event_listener_with_callback(kind, f.as_ref().unchecked_ref())
        .map_err(|_| format!("could not listen for {kind}"))?;
    // the listeners live as long as the page
    f.forget();
    Ok(())
}
