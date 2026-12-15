//! What a demo's keys and mouse do to its scene, as the native demo
//! does it: in a first-person scene WASD or the arrows walk, Space and
//! Shift rise and sink, and the mouse looks while it is grabbed (the
//! level's walls stop the walker); in the instancing scene 1 to 4 pick
//! the cubes and m the rows sent; in the rooms 1 to 4 pick the moving
//! lights, h turns shadows off and on, f the finishing. Keys are named
//! as the browser's `KeyboardEvent.code` names them. No GPU.

mod keys;
mod look;
mod play;

pub use look::Look;
pub use play::Play;
