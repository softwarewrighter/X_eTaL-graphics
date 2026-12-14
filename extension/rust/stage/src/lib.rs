//! The graphics extension's lights, skies and sprays (the Quake tier),
//! and how frames are finished, which it binds as `lights`, `relight`,
//! `sun`, `shadows`, `ambient`, `skylight`, `sky`, `spray`, `at` and
//! `post`.

mod args;
mod lights;
mod stage;

pub use lights::{ambient, lights, relight, shadows, skylight, sun};
pub use stage::{at, post, sky, spray};
