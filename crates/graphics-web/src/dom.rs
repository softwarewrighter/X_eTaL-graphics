//! The page's elements, as the app needs them.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, HtmlCanvasElement, Window};

use crate::page::device_size;

pub(crate) fn window() -> Result<Window, String> {
    web_sys::window().ok_or_else(|| "no window".to_string())
}

fn document() -> Result<Document, String> {
    window()?
        .document()
        .ok_or_else(|| "no document".to_string())
}

/// Put `text` in the element with `id` (nothing if there is none).
pub fn set_text(id: &str, text: &str) {
    if let Some(e) = document().ok().and_then(|d| d.get_element_by_id(id)) {
        e.set_text_content(Some(text));
    }
}

/// Whether the browser offers WebGPU (`navigator.gpu`).
pub fn has_webgpu() -> bool {
    window()
        .map(|w| js_sys::Reflect::get(&w.navigator(), &JsValue::from_str("gpu")))
        .is_ok_and(|gpu| gpu.is_ok_and(|g| !g.is_undefined() && !g.is_null()))
}

/// The page's canvas (`id="view"`).
pub fn canvas() -> Result<HtmlCanvasElement, String> {
    document()?
        .get_element_by_id("view")
        .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
        .ok_or_else(|| "the page has no canvas with id \"view\"".to_string())
}

/// Size the canvas's drawing buffer to its displayed size in device
/// pixels; its size.
pub fn fit(canvas: &HtmlCanvasElement) -> (u32, u32) {
    let ratio = window().map(|w| w.device_pixel_ratio()).unwrap_or(1.0);
    let css = (canvas.client_width() as f64, canvas.client_height() as f64);
    let (w, h) = device_size(css, ratio);
    if canvas.width() != w || canvas.height() != h {
        canvas.set_width(w);
        canvas.set_height(h);
    }
    (w, h)
}

/// Ask to lock the mouse to `canvas` (pointer lock). A browser that
/// refuses (headless Chrome, a frame without permission) answers with a
/// rejected promise, taken quietly: dragging still looks.
pub fn lock_pointer(canvas: &HtmlCanvasElement) {
    let ask = js_sys::Reflect::get(canvas, &JsValue::from_str("requestPointerLock"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    let answer = ask.and_then(|f| f.call0(canvas).ok());
    if let Some(promise) = answer.and_then(|a| a.dyn_into::<js_sys::Promise>().ok()) {
        let quiet = wasm_bindgen::closure::Closure::<dyn FnMut(JsValue)>::new(|_| {});
        let _ = promise.catch(&quiet);
        // a few bytes a click, kept until the promise settles
        quiet.forget();
    }
}
