//! An adapter's capabilities as plain data: the features and limits
//! the profiles are computed from (plan P10), independent of wgpu.

use std::fmt;

use serde::Serialize;

/// An optional GPU feature we report and classify on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Feature {
    IndirectFirstInstance,
    MultiDrawIndirectCount,
    TimestampQuery,
    ShaderF16,
    Float32Filterable,
    TextureCompressionBc,
    TextureCompressionEtc2,
    TextureCompressionAstc,
    RayQuery,
    MeshShader,
}

impl Feature {
    /// Every feature, in the order reports list them.
    pub const ALL: [Feature; 10] = [
        Feature::IndirectFirstInstance,
        Feature::MultiDrawIndirectCount,
        Feature::TimestampQuery,
        Feature::ShaderF16,
        Feature::Float32Filterable,
        Feature::TextureCompressionBc,
        Feature::TextureCompressionEtc2,
        Feature::TextureCompressionAstc,
        Feature::RayQuery,
        Feature::MeshShader,
    ];

    /// The kebab-case name reports and JSON use.
    pub fn name(self) -> &'static str {
        match self {
            Feature::IndirectFirstInstance => "indirect-first-instance",
            Feature::MultiDrawIndirectCount => "multi-draw-indirect-count",
            Feature::TimestampQuery => "timestamp-query",
            Feature::ShaderF16 => "shader-f16",
            Feature::Float32Filterable => "float32-filterable",
            Feature::TextureCompressionBc => "texture-compression-bc",
            Feature::TextureCompressionEtc2 => "texture-compression-etc2",
            Feature::TextureCompressionAstc => "texture-compression-astc",
            Feature::RayQuery => "ray-query",
            Feature::MeshShader => "mesh-shader",
        }
    }
}

impl fmt::Display for Feature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The limits the profiles depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct KeyLimits {
    pub max_texture_dimension_2d: u32,
    pub max_bind_groups: u32,
    pub max_storage_buffers_per_shader_stage: u32,
    pub max_storage_buffer_binding_size: u64,
    pub max_buffer_size: u64,
    pub max_compute_invocations_per_workgroup: u32,
}

impl KeyLimits {
    /// G1's minimum: WebGPU's default limits.
    pub const G1_MIN: KeyLimits = KeyLimits {
        max_texture_dimension_2d: 8192,
        max_bind_groups: 4,
        max_storage_buffers_per_shader_stage: 8,
        max_storage_buffer_binding_size: 128 << 20,
        max_buffer_size: 256 << 20,
        max_compute_invocations_per_workgroup: 256,
    };

    /// G2's minimum: large textures and gigabyte buffers.
    pub const G2_MIN: KeyLimits = KeyLimits {
        max_texture_dimension_2d: 16384,
        max_storage_buffer_binding_size: 1 << 30,
        max_buffer_size: 1 << 30,
        ..KeyLimits::G1_MIN
    };

    /// Whether every limit here is at least `min`'s.
    pub fn meets(&self, min: &KeyLimits) -> bool {
        self.max_texture_dimension_2d >= min.max_texture_dimension_2d
            && self.max_bind_groups >= min.max_bind_groups
            && self.max_storage_buffers_per_shader_stage >= min.max_storage_buffers_per_shader_stage
            && self.max_storage_buffer_binding_size >= min.max_storage_buffer_binding_size
            && self.max_buffer_size >= min.max_buffer_size
            && self.max_compute_invocations_per_workgroup
                >= min.max_compute_invocations_per_workgroup
    }
}

/// What an adapter can do, as the classification sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Capabilities {
    /// Compute shaders are supported.
    pub compute: bool,
    /// The adapter meets WebGPU's downlevel requirements in full.
    pub webgpu_compliant: bool,
    /// The optional features present.
    pub features: Vec<Feature>,
    /// The limits that matter for the profiles.
    pub limits: KeyLimits,
}

impl Capabilities {
    /// Whether `feature` is present.
    pub fn has(&self, feature: Feature) -> bool {
        self.features.contains(&feature)
    }
}
