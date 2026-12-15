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

/// What the keys do in `scene`, as the line under the canvas says it.
pub fn keys(scene: Scene) -> &'static str {
    match scene {
        Scene::Triangle | Scene::Cube => "",
        Scene::Walk | Scene::Maze => {
            "click to look with the mouse (Escape lets go), or drag; WASD or the arrows walk"
        }
        Scene::Instancing => {
            "keys 1 to 4: 100, 1,000, 10,000 or 100,000 cubes; m: send a tenth of the rows a frame"
        }
        Scene::Rooms => {
            "click to look with the mouse (Escape lets go), or drag; WASD or the arrows walk; \
1 to 4: 16 to 1,024 moving lights; h: shadows; f: finishing (bloom, ambient occlusion, tonemapping)"
        }
    }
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
