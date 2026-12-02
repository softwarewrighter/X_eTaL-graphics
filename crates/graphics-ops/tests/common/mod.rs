//! The graphics under test (skipped with a message when this host has
//! no adapter).

use graphics_core::Error;
use graphics_ops::Graphics;

/// XETAL_GFX_BACKEND (as for xetal-gfx), else the platform's primary.
pub fn graphics() -> Option<Graphics> {
    let backend = std::env::var("XETAL_GFX_BACKEND").unwrap_or_else(|_| "auto".into());
    match Graphics::open(&backend) {
        Ok(g) => Some(g),
        Err(Error::NoAdapter(b)) => {
            eprintln!("SKIP: no {b} adapter on this host");
            None
        }
        Err(e) => panic!("cannot open the GPU: {e}"),
    }
}
