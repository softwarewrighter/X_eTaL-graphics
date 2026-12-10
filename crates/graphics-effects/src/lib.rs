//! What a scene has besides its meshes: a sky drawn behind everything
//! (its colors from the zenith to the ground, and the sun), and sprays
//! of particles (an emitter's particles worked out for any time, drawn
//! as glowing spots added to what is behind).

mod emitter;
mod pipe;
mod sky;
mod spray;

pub use emitter::{Emitter, Particle, particles};
pub use sky::Sky;
pub use spray::Spray;
