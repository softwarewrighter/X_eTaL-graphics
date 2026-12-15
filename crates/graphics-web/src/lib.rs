//! The live demo: the native demos' scenes drawn in a browser by the
//! same renderer, through WebGPU only (no fallback to WebGL, plan P5),
//! with the same frame timing line and keys (graphics-play). `page` is
//! plain Rust, tested natively; `app`, `clock`, `dom` and `input` run in
//! the browser (wasm32 only).

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod clock;
#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod input;
pub mod page;
