//! The graphics extension's lights, skies and sprays (the Quake tier),
//! which it binds as `lights`, `relight`, `sun`, `sky`, `spray` and `at`.

mod stage;

pub use stage::{at, lights, relight, sky, spray, sun};
