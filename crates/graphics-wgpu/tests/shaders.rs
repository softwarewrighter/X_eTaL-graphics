//! Every WGSL shader in shaders/wgsl/ parses and validates (naga), as
//! the renderer loads it: a shader that calls lib/shade.wgsl's `shade`
//! with the lighting library (lib/shade.wgsl, lib/lights.wgsl, then
//! lib/maps.wgsl) appended. The library validates alone too.

use std::path::Path;

#[test]
fn every_wgsl_shader_validates() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/wgsl");
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    let library = read("lib/shade.wgsl") + &read("lib/lights.wgsl") + &read("lib/maps.wgsl");
    let mut checked = 0;
    // every shader in the directory, and its lib/ as the library alone
    let paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    for path in paths {
        let src = if path.ends_with("lib") {
            library.clone()
        } else if path.extension().is_some_and(|e| e == "wgsl") {
            let src = std::fs::read_to_string(&path).unwrap();
            match src.contains("shade(") {
                true => src + &library,
                false => src,
            }
        } else {
            continue;
        };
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
    assert!(checked > 0, "no shaders found in {}", dir.display());
}
