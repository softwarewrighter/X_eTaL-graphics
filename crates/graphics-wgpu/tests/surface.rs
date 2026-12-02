//! The window-surface decisions that need no window.

use graphics_image::Size;
use graphics_wgpu::{pick_format, present_mode, render_format, surface_size};

#[test]
fn a_zero_sized_window_has_no_surface_size() {
    assert_eq!(surface_size(0, 600), None);
    assert_eq!(surface_size(800, 0), None);
    assert_eq!(surface_size(800, 600), Some(Size::new(800, 600)));
}

#[test]
fn vsync_on_waits_for_the_display_and_off_does_not() {
    assert_eq!(present_mode(true), wgpu::PresentMode::AutoVsync);
    assert_eq!(present_mode(false), wgpu::PresentMode::AutoNoVsync);
}

#[test]
fn an_srgb_format_is_preferred_so_colors_match_offscreen_renders() {
    use wgpu::TextureFormat::*;
    assert_eq!(
        pick_format(&[Bgra8Unorm, Bgra8UnormSrgb]),
        Some(Bgra8UnormSrgb)
    );
    // a browser's canvas offers no sRGB format: take one with an sRGB
    // view (render_format), not a float one
    assert_eq!(
        pick_format(&[Rgba16Float, Bgra8Unorm, Rgba8Unorm]),
        Some(Bgra8Unorm)
    );
    assert_eq!(pick_format(&[Rgba16Float]), Some(Rgba16Float));
    assert_eq!(pick_format(&[]), None);
}

#[test]
fn scenes_render_through_an_srgb_view_where_one_exists() {
    use wgpu::TextureFormat::*;
    assert_eq!(render_format(Bgra8Unorm), Bgra8UnormSrgb);
    assert_eq!(render_format(Rgba8Unorm), Rgba8UnormSrgb);
    assert_eq!(render_format(Bgra8UnormSrgb), Bgra8UnormSrgb);
    assert_eq!(render_format(Rgba16Float), Rgba16Float);
}
