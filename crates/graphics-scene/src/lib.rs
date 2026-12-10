//! Which scene to draw, by name, what changes it from frame to frame,
//! and how textures are sampled (graphics-scenes re-exports them). No
//! GPU.
mod filter;
mod scene;

pub use filter::Filter;
pub use scene::{FieldParams, RoomsParams, Scene, SceneParams};
