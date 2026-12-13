//! Where shadows are drawn from (no GPU): the sun's cascades, each an
//! orthographic view over a slice of the camera's view, and the six
//! faces about a point light, each a perspective view of a sixth of
//! everything around it.

mod faces;
mod sun;

pub use faces::{face_of, faces};
pub use sun::{CASCADES, SHADOW_DISTANCE, Sun, cascade_of, sun_cascades};
