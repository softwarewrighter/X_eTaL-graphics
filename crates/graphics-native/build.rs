//! Emits `BUILD_HOST`, `GIT_HASH` and `BUILD_TIMESTAMP` for the
//! `--version` block, following the Software Wrighter CLI convention
//! (as `../X_eTaL`'s xetal-command does). `XETAL_GFX_BUILD_HOST`,
//! `XETAL_GFX_BUILD_SHA` and `XETAL_GFX_BUILD_TIMESTAMP` override each.

use std::process::Command;

fn given(name: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={name}");
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn run(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn main() {
    let host = given("XETAL_GFX_BUILD_HOST").unwrap_or_else(|| run("hostname", &[]));
    println!("cargo:rustc-env=BUILD_HOST={host}");
    let hash = given("XETAL_GFX_BUILD_SHA")
        .unwrap_or_else(|| run("git", &["rev-parse", "--short", "HEAD"]));
    println!("cargo:rustc-env=GIT_HASH={hash}");
    let stamp = given("XETAL_GFX_BUILD_TIMESTAMP")
        .unwrap_or_else(|| run("date", &["+%Y-%m-%dT%H:%M:%S%z"]));
    println!("cargo:rustc-env=BUILD_TIMESTAMP={stamp}");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs/heads");
    println!("cargo:rerun-if-changed=build.rs");
}
