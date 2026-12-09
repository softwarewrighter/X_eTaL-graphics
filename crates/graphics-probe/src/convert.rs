//! wgpu's adapter data to graphics-core's plain types.

use graphics_core::{Capabilities, Feature, KeyLimits};

/// The wgpu flag for each of our features.
fn flag(feature: Feature) -> wgpu::Features {
    match feature {
        Feature::IndirectFirstInstance => wgpu::Features::INDIRECT_FIRST_INSTANCE,
        Feature::MultiDrawIndirectCount => wgpu::Features::MULTI_DRAW_INDIRECT_COUNT,
        Feature::TimestampQuery => wgpu::Features::TIMESTAMP_QUERY,
        Feature::ShaderF16 => wgpu::Features::SHADER_F16,
        Feature::Float32Filterable => wgpu::Features::FLOAT32_FILTERABLE,
        Feature::TextureCompressionBc => wgpu::Features::TEXTURE_COMPRESSION_BC,
        Feature::TextureCompressionEtc2 => wgpu::Features::TEXTURE_COMPRESSION_ETC2,
        Feature::TextureCompressionAstc => wgpu::Features::TEXTURE_COMPRESSION_ASTC,
        Feature::RayQuery => wgpu::Features::EXPERIMENTAL_RAY_QUERY,
        Feature::MeshShader => wgpu::Features::EXPERIMENTAL_MESH_SHADER,
    }
}

/// Our features present in `features`, in report order.
pub fn features_of(features: wgpu::Features) -> Vec<Feature> {
    Feature::ALL
        .into_iter()
        .filter(|&f| features.contains(flag(f)))
        .collect()
}

/// The limits the profiles depend on.
pub fn key_limits_of(l: &wgpu::Limits) -> KeyLimits {
    KeyLimits {
        max_texture_dimension_2d: l.max_texture_dimension_2d,
        max_bind_groups: l.max_bind_groups,
        max_storage_buffers_per_shader_stage: l.max_storage_buffers_per_shader_stage,
        max_storage_buffer_binding_size: l.max_storage_buffer_binding_size,
        max_buffer_size: l.max_buffer_size,
        max_compute_invocations_per_workgroup: l.max_compute_invocations_per_workgroup,
    }
}

/// An adapter's capabilities as the classification sees them.
pub fn capabilities_of(adapter: &wgpu::Adapter) -> Capabilities {
    let downlevel = adapter.get_downlevel_capabilities();
    Capabilities {
        compute: downlevel
            .flags
            .contains(wgpu::DownlevelFlags::COMPUTE_SHADERS),
        webgpu_compliant: downlevel.is_webgpu_compliant(),
        features: features_of(adapter.features()),
        limits: key_limits_of(&adapter.limits()),
    }
}

/// The device type in the words reports use.
pub fn device_type_name(t: wgpu::DeviceType) -> &'static str {
    match t {
        wgpu::DeviceType::IntegratedGpu => "integrated",
        wgpu::DeviceType::DiscreteGpu => "discrete",
        wgpu::DeviceType::VirtualGpu => "virtual",
        wgpu::DeviceType::Cpu => "cpu",
        wgpu::DeviceType::Other => "other",
    }
}
