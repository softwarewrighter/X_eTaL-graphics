//! Light from all around a scene: an environment (now a sky) made a
//! map by direction, blurred once for each of a few roughnesses, and
//! the light it gives a surface facing each way (its irradiance). The
//! lit shaders look these up for image-based lighting (no GPU here).

mod filter;
mod map;

pub use filter::{Environment, LEVELS, Level};
pub use map::{direction, place, sky};
