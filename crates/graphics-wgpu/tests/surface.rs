//! The window-surface decisions that need no window.

use graphics_image::Size;
use graphics_wgpu::{pick_format, present_mode, surface_size};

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
    assert_eq!(pick_format(&[Rgba16Float, Bgra8Unorm]), Some(Rgba16Float));
    assert_eq!(pick_format(&[]), None);
}
