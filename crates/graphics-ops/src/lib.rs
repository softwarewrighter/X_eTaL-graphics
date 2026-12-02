//! The operations an X_eTaL program drives (plan P8), as a Rust API
//! the graphics extension wraps one function each. Everything crosses
//! as Ints, Floats and arrays of them: resources are Int ids from
//! graphics-ids, checked for kind and generation on every use; meshes,
//! grids and sprites arrive as flat arrays; every misuse is an error
//! message, never a panic. No windows here: targets are offscreen
//! (windows come with the host, docs/plan.md P12).

pub mod arrays;
mod camera;
mod create;
mod graphics;
mod render;

pub use graphics::{Graphics, Metrics};
