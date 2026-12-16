//! A glTF material's texture maps on the GPU, as lib/maps.wgsl reads
//! them (group 0, bindings 3 to 7): base color and emissive as sRGB,
//! metal-roughness, normal and occlusion as data, each with its mipmaps.
//! A map not given is a plain 1x1 one that changes nothing.

mod maps;

pub use maps::{MAP_KINDS, MapKind, Maps};
