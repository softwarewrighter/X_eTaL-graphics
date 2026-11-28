//! The --version block (Software Wrighter CLI convention).

use graphics_native::version::VERSION;

#[test]
fn version_block_names_copyright_license_and_repository_then_build_info() {
    let lines: Vec<&str> = VERSION.lines().collect();
    assert_eq!(lines[0], env!("CARGO_PKG_VERSION"));
    assert_eq!(lines[1], "Copyright (c) 2026 Michael A Wright");
    assert_eq!(lines[2], "License: MIT");
    assert_eq!(
        lines[3],
        "Repository: https://github.com/softwarewrighter/X_eTaL-graphics"
    );
    assert_eq!(lines[5], "Build Information");
    assert!(lines[6].starts_with("  Host: "));
    assert!(lines[7].starts_with("  Commit: "));
    assert!(lines[8].starts_with("  Timestamp: "));
}
