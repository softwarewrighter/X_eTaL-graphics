//! The graphics extension's lights, skies and sprays (the Quake tier),
//! which it binds as `lights`, `relight`, `sun`, `shadows`, `sky`, `spray`
//! and `at`.

mod args;
mod lights;
mod stage;

pub use lights::{lights, relight, shadows, sun};
pub use stage::{at, sky, spray};
