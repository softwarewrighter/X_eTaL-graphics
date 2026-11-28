//! Capability profiles from features and limits only (plan P10).

use graphics_core::{Capabilities, Feature, KeyLimits, Profile, classify};

fn webgpu_baseline() -> Capabilities {
    Capabilities {
        compute: true,
        webgpu_compliant: true,
        features: vec![],
        limits: KeyLimits::G1_MIN,
    }
}

fn desktop() -> Capabilities {
    Capabilities {
        features: vec![Feature::IndirectFirstInstance, Feature::TimestampQuery],
        limits: KeyLimits::G2_MIN,
        ..webgpu_baseline()
    }
}

#[test]
fn the_webgpu_baseline_is_g1() {
    assert_eq!(classify(&webgpu_baseline()), Profile::G1);
}

#[test]
fn no_compute_is_g0() {
    let caps = Capabilities {
        compute: false,
        ..webgpu_baseline()
    };
    assert_eq!(classify(&caps), Profile::G0);
}

#[test]
fn a_noncompliant_adapter_is_g0() {
    let caps = Capabilities {
        webgpu_compliant: false,
        ..webgpu_baseline()
    };
    assert_eq!(classify(&caps), Profile::G0);
}

#[test]
fn any_limit_below_the_baseline_is_g0() {
    let mut caps = webgpu_baseline();
    caps.limits.max_storage_buffers_per_shader_stage = 4;
    assert_eq!(classify(&caps), Profile::G0);
    let mut caps = webgpu_baseline();
    caps.limits.max_texture_dimension_2d = 4096;
    assert_eq!(classify(&caps), Profile::G0);
}

#[test]
fn indirect_first_instance_timestamps_and_big_limits_are_g2() {
    assert_eq!(classify(&desktop()), Profile::G2);
}

#[test]
fn g2_features_without_g2_limits_stay_g1() {
    let caps = Capabilities {
        limits: KeyLimits::G1_MIN,
        ..desktop()
    };
    assert_eq!(classify(&caps), Profile::G1);
}

#[test]
fn g2_limits_without_timestamps_stay_g1() {
    let caps = Capabilities {
        features: vec![Feature::IndirectFirstInstance],
        ..desktop()
    };
    assert_eq!(classify(&caps), Profile::G1);
}

#[test]
fn ray_query_or_mesh_shaders_on_top_of_g2_are_g3() {
    for extra in [Feature::RayQuery, Feature::MeshShader] {
        let mut caps = desktop();
        caps.features.push(extra);
        assert_eq!(classify(&caps), Profile::G3, "{extra}");
    }
}

#[test]
fn ray_query_without_g2_is_not_g3() {
    let mut caps = webgpu_baseline();
    caps.features.push(Feature::RayQuery);
    assert_eq!(classify(&caps), Profile::G1);
}

#[test]
fn feature_names_are_kebab_case() {
    let names: Vec<String> = Feature::ALL.iter().map(|f| f.to_string()).collect();
    assert_eq!(
        names,
        [
            "indirect-first-instance",
            "multi-draw-indirect-count",
            "timestamp-query",
            "shader-f16",
            "float32-filterable",
            "texture-compression-bc",
            "texture-compression-etc2",
            "texture-compression-astc",
            "ray-query",
            "mesh-shader",
        ]
    );
}

#[test]
fn g1_minimum_is_the_webgpu_default_limits() {
    let l = KeyLimits::G1_MIN;
    assert_eq!(l.max_texture_dimension_2d, 8192);
    assert_eq!(l.max_bind_groups, 4);
    assert_eq!(l.max_storage_buffers_per_shader_stage, 8);
    assert_eq!(l.max_storage_buffer_binding_size, 128 << 20);
    assert_eq!(l.max_buffer_size, 256 << 20);
    assert_eq!(l.max_compute_invocations_per_workgroup, 256);
}
