//! The adapter report and its JSON schema (`xetal-gfx info --json`).

use graphics_core::{AdapterReport, Capabilities, InfoReport, KeyLimits, Profile};

fn adapter() -> AdapterReport {
    let capabilities = Capabilities {
        compute: true,
        webgpu_compliant: true,
        features: vec![graphics_core::Feature::TimestampQuery],
        limits: KeyLimits::G1_MIN,
    };
    AdapterReport::new(
        "Test GPU".into(),
        "metal".into(),
        "integrated".into(),
        ("drv".into(), "1.0".into()),
        (0x106b, 0x1234),
        capabilities,
    )
}

#[test]
fn the_profile_is_computed_from_the_capabilities() {
    assert_eq!(adapter().profile, Profile::G1);
}

#[test]
fn json_has_a_schema_version_and_stable_keys() {
    let report = InfoReport::new("macos", "auto", "metal", vec![adapter()]);
    let json: serde_json::Value = serde_json::to_value(&report).unwrap();
    assert_eq!(json["schema"], 1);
    assert_eq!(json["platform"], "macos");
    assert_eq!(json["requested"], "auto");
    assert_eq!(json["backend"], "metal");
    let a = &json["adapters"][0];
    let mut keys: Vec<&str> = a.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "backend",
            "capabilities",
            "device_id",
            "device_type",
            "driver",
            "driver_info",
            "name",
            "profile",
            "vendor_id"
        ]
    );
    assert_eq!(a["profile"], "G1");
    assert_eq!(a["capabilities"]["features"][0], "timestamp-query");
    assert_eq!(a["capabilities"]["limits"]["max_bind_groups"], 4);
}
