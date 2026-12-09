//! The live demo: the triangle and the turning cube drawn in a browser
//! by the same renderer as the native demos, through WebGPU only (no
//! fallback to WebGL, plan P5), with the same frame timing line.
//! `page` is plain Rust, tested natively; `app` and `dom` run in the
//! browser (wasm32 only).

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod clock;
#[cfg(target_arch = "wasm32")]
mod dom;
pub mod page;
