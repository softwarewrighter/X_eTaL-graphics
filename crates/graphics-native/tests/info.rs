//! The text `xetal-gfx info` prints.

use graphics_core::{AdapterReport, Capabilities, Feature, InfoReport, KeyLimits};
use graphics_native::info::info_text;

fn report(features: Vec<Feature>) -> InfoReport {
    let caps = Capabilities {
        compute: true,
        webgpu_compliant: true,
        features,
        limits: KeyLimits::G1_MIN,
    };
    let adapter = AdapterReport::new(
        "Test GPU".into(),
        "metal".into(),
        "integrated".into(),
        ("".into(), "".into()),
        (0x106b, 0x1a),
        caps,
    );
    InfoReport::new("macos", "auto", "metal", vec![adapter])
}

#[test]
fn info_lists_platform_backend_and_each_adapter() {
    let text = info_text(&report(vec![Feature::TimestampQuery, Feature::ShaderF16]));
    assert_eq!(
        text,
        "platform: macos\n\
         backend: metal (requested auto)\n\
         adapter 0: Test GPU\n\
         \x20 backend: metal\n\
         \x20 device type: integrated\n\
         \x20 driver: (not reported)\n\
         \x20 driver info: (not reported)\n\
         \x20 vendor/device: 0x106b / 0x001a\n\
         \x20 profile: G1 (portable modern)\n\
         \x20 compute: yes, WebGPU compliant: yes\n\
         \x20 features: timestamp-query, shader-f16\n\
         \x20 limits: texture 2d 8192, bind groups 4, storage buffers/stage 8, \
         storage binding 128 MiB, buffer 256 MiB, workgroup invocations 256\n"
    );
}

#[test]
fn no_features_says_none() {
    assert!(info_text(&report(vec![])).contains("  features: none\n"));
}

#[test]
fn inexact_sizes_show_bytes_and_an_approximation() {
    let mut r = report(vec![]);
    r.adapters[0].capabilities.limits.max_buffer_size = 4294967295;
    let text = info_text(&r);
    assert!(
        text.contains("buffer 4294967295 bytes (4.00 GiB)"),
        "{text}"
    );
}
