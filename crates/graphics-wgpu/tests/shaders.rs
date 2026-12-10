//! Every WGSL shader in shaders/wgsl/ parses and validates (naga), as
//! the renderer loads it: a shader that calls lib/shade.wgsl's `shade`
//! with that file appended. The library validates alone too.

use std::path::Path;

#[test]
fn every_wgsl_shader_validates() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/wgsl");
    let shade = std::fs::read_to_string(dir.join("lib/shade.wgsl")).unwrap();
    let mut checked = 0;
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.push(dir.join("lib/shade.wgsl"));
    for path in paths {
        if path.extension().is_some_and(|e| e == "wgsl") {
            let mut src = std::fs::read_to_string(&path).unwrap();
            if src.contains("shade(") && !path.ends_with("lib/shade.wgsl") {
                src.push_str(&shade);
            }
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
