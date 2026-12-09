//! The browser's frame clock and the page's address.

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::dom::window;

/// Run `f` before the next repaint.
pub fn next_frame(f: &Closure<dyn FnMut()>) {
    if let Ok(w) = window() {
        let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
    }
}

/// The page address's fragment (`#cube`), or empty.
pub fn hash() -> String {
    window()
        .and_then(|w| w.location().hash().map_err(|_| String::new()))
        .unwrap_or_default()
}
