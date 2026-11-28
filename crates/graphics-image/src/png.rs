//! PNG files: errors are messages naming the path.

use std::path::Path;

use crate::{Rgba8, Size};

/// Read a PNG as RGBA8.
pub fn load_png(path: &Path) -> Result<Rgba8, String> {
    let img = image::open(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?
        .into_rgba8();
    let size = Size::new(img.width(), img.height());
    Rgba8::new(size, img.into_raw())
}

/// Write RGBA8 as a PNG, creating the directory if needed.
pub fn save_png(img: &Rgba8, path: &Path) -> Result<(), String> {
    let fail = |e: &dyn std::fmt::Display| format!("cannot write {}: {e}", path.display());
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| fail(&e))?;
    }
    image::save_buffer(
        path,
        &img.data,
        img.size.width,
        img.size.height,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| fail(&e))
}
