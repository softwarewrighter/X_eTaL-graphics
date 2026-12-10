//! The native window demos of X_eTaL-graphics: a scene in a window with
//! frame timing (`xetal-gfx demo`), and what each platform needs for
//! windows and GPU drivers (`platform`).

mod app;
mod field;
mod frame;
mod input;
mod rooms;
mod window;

pub use app::{DemoOptions, run};
pub use graphics_platform as platform;
