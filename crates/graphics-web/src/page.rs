//! What the live page says, as plain functions of what it knows.

use graphics_wgpu::Scene;

/// Said when the browser has no WebGPU (`navigator.gpu` is missing).
pub const NO_WEBGPU: &str = "This browser does not offer WebGPU, which this demo \
needs (there is no fallback to WebGL). WebGPU is in current Chrome and Edge, \
Safari 26 and later, and Firefox on Windows; on Linux it may need a flag.";

/// Where, from what and when this page was built, as the footer shows it.
pub fn build_text() -> String {
    format!(
        "Build ({} {} {})",
        env!("BUILD_HOST"),
        env!("GIT_HASH"),
        env!("BUILD_TIMESTAMP")
    )
}

/// The line above the canvas: what is drawn, on what.
pub fn banner(scene: Scene, adapter: &str, format: wgpu::TextureFormat) -> String {
    let adapter = if adapter.is_empty() {
        "the browser's GPU"
    } else {
        adapter
    };
    format!("{scene} on webgpu ({adapter}), {format:?}")
}

/// The scene a page address asks for (`#cube`), else the triangle.
pub fn scene_from_hash(hash: &str) -> Scene {
    hash.trim_start_matches('#')
        .parse()
        .unwrap_or(Scene::Triangle)
}

/// The canvas's size in device pixels for its size in CSS pixels at a
/// device pixel ratio; never zero.
pub fn device_size(css: (f64, f64), ratio: f64) -> (u32, u32) {
    let px = |v: f64| ((v * ratio).round() as u32).max(1);
    (px(css.0), px(css.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_picks_the_scene() {
        assert_eq!(scene_from_hash("#cube"), Scene::Cube);
        assert_eq!(scene_from_hash("#triangle"), Scene::Triangle);
        assert_eq!(scene_from_hash(""), Scene::Triangle);
        assert_eq!(scene_from_hash("#teapot"), Scene::Triangle);
    }

    #[test]
    fn the_banner_names_the_scene_and_the_gpu() {
        let f = wgpu::TextureFormat::Bgra8UnormSrgb;
        assert_eq!(
            banner(Scene::Cube, "", f),
            "cube on webgpu (the browser's GPU), Bgra8UnormSrgb"
        );
        assert_eq!(
            banner(Scene::Triangle, "Apple M1", f),
            "triangle on webgpu (Apple M1), Bgra8UnormSrgb"
        );
    }

    #[test]
    fn device_pixels_follow_the_ratio_and_are_never_zero() {
        assert_eq!(device_size((480.0, 360.0), 2.0), (960, 720));
        assert_eq!(device_size((100.4, 0.0), 1.0), (100, 1));
    }

    #[test]
    fn the_build_is_named() {
        assert!(build_text().starts_with("Build ("));
    }
}
