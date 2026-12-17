//! A glTF material's texture maps, read for graphics-gltf: the GLB's PNG
//! and JPEG images decoded once, and each material's maps (base color,
//! metal-roughness, emissive, normal, occlusion) through TEXCOORD_0,
//! with a normal map's scale and an occlusion map's strength applied.
//! What is not supported yet (a second set of texture coordinates,
//! images outside the GLB, a base color map with alpha) is an error
//! naming it. No GPU.

mod bake;
mod maps;

pub use maps::{Maps, decode, of};
