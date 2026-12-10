//! Point lights, and the light lists of clustered forward shading: the
//! view is cut into 16 by 9 tiles across and 24 slices deep (slices
//! growing with distance), and each cluster lists the lights whose
//! reach touches it, so a pixel shades with its cluster's few lights
//! instead of every light. No GPU: the lists are made here and sent;
//! shaders/wgsl/lib/lights.wgsl finds a pixel's cluster the same way.

mod assign;
mod grid;
mod light;

pub use assign::{Clustered, assign};
pub use grid::{CLUSTERS, SLICES, TILES_X, TILES_Y, Z_FAR, Z_NEAR, cluster_of, slice_of};
pub use light::PointLight;
