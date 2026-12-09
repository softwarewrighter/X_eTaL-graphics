//! The graphics extension's state (which re-exports it as `state`): the
//! one open graphics its functions share, and X_eTaL's arguments read
//! as ids, Ints and Floats.

mod state;

pub use state::{floats, id, install, ints, whole, with};
