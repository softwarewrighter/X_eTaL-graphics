//! A frame's point lights on the GPU, for clustered forward shading:
//! the lights, each cluster's range and the light numbers it lists
//! (graphics-clusters makes them), bound as group 1 of every lit shader
//! (shaders/wgsl/lib/lights.wgsl reads them), and how strong the sun is
//! with them. With no lights and the full sun nothing is sent and a
//! lit shader adds nothing. The sun and the first lights may cast
//! shadows: their maps are here, drawn by graphics-shadows from what
//! each caster gives (Caster). The light from all around is a white
//! light of some strength (`ambient`), or an environment's
//! (`environment`, from graphics-environment): image-based lighting.

mod around;
mod buffers;
mod caster;
mod frame;
mod lights;
mod maps;

pub use around::AMBIENT;
pub use buffers::layout;
pub use caster::Caster;
pub use lights::{Lights, SUN};
pub use maps::{MOST_CASTERS, POINT_SIZE, SUN_SIZE, ShadowMaps};
