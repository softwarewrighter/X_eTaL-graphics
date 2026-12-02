//! Helpers shared by the offscreen test files: the GPU under test and
//! the goldens.

use std::path::Path;

use graphics_core::{Backend, Error};
use graphics_image::Golden;
use graphics_wgpu::Gpu;

/// The backend under test: XETAL_GFX_BACKEND (as for xetal-gfx), else
/// the platform's primary.
pub fn gpu() -> Option<Gpu> {
    let backend = match std::env::var("XETAL_GFX_BACKEND") {
        Ok(name) => name.parse().unwrap_or_else(|e| panic!("{e}")),
        Err(_) => Backend::Auto,
    };
    match Gpu::new(backend) {
        Ok(g) => Some(g),
        Err(Error::NoAdapter(b)) => {
            eprintln!("SKIP: no {b} adapter on this host");
            None
        }
        Err(e) => panic!("cannot open the GPU: {e}"),
    }
}

pub fn golden() -> Golden {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let bless = std::env::var("XETAL_GFX_BLESS").is_ok_and(|v| v == "1");
    Golden::new(root.join("tests/golden"), root.join("work/golden"), bless)
}
