//! How a window's surface is configured, as pure functions of what the
//! window and the adapter report (tested without a GPU).

use graphics_image::Size;

/// The surface size for a window's inner size; None when minimized.
pub fn surface_size(width: u32, height: u32) -> Option<Size> {
    (width > 0 && height > 0).then_some(Size::new(width, height))
}

/// The present mode for vsync on or off (falling back as wgpu allows).
pub fn present_mode(vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

/// The first sRGB format offered, else the first format.
pub fn pick_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    formats
        .iter()
        .find(|f| f.is_srgb())
        .or(formats.first())
        .copied()
}
