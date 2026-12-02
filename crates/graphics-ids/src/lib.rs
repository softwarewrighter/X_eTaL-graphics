//! Resource ids for X_eTaL-graphics. ABI V1 has no handles, so a
//! resource (a window, mesh, camera, grid, sprites, texture) is named by
//! an X_eTaL Int that packs its kind, a slot and the slot's generation
//! (docs/xetal-asks.md question 3). Every use is checked: an id of
//! another kind, a made-up id, or one already released is an error
//! with a message, never a crash. No GPU here.

mod access;
mod id;
mod kind;
mod registry;

pub use id::{IdError, MAX_SLOTS};
pub use kind::Kind;
pub use registry::Registry;
