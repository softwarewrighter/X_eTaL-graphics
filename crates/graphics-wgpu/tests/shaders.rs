//! Every WGSL shader in shaders/wgsl/ parses and validates (naga).

use std::path::Path;

#[test]
fn every_wgsl_shader_validates() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/wgsl");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "wgsl") {
            let src = std::fs::read_to_string(&path).unwrap();
            let module = naga::front::wgsl::parse_str(&src)
                .unwrap_or_else(|e| panic!("{}: {}", path.display(), e.emit_to_string(&src)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
            checked += 1;
        }
    }
    assert!(checked > 0, "no shaders found in {}", dir.display());
}
