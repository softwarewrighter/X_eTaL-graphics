//! Skinning on the GPU (try-3D-modelling-engines' ask T4): a compute pass
//! (shaders/wgsl/skin.wgsl) that writes a skinned mesh's vertices,
//! posed by its joints' matrices, into the buffer it is drawn from, so
//! every pipeline that draws a lit mesh (lit, instanced, shadows,
//! occlusion) draws it posed with no change. An adapter without compute
//! shaders is an error, never a quiet fallback.

mod skinning;

pub use skinning::Skinning;
