//! Platform-specific window and event-loop setup (plan P6). Everything
//! outside this module is the same on every platform; what differs is
//! here, behind cfg, and `scripts/check-targets.sh` compiles it all.

use graphics_core::Error;
use winit::event_loop::EventLoop;
use winit::window::WindowAttributes;

#[cfg(target_os = "android")]
mod android;
#[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
mod linux;

/// The window's initial size in logical pixels.
const SIZE: (f64, f64) = (960.0, 720.0);

/// The attributes of a demo window titled `title`.
pub fn window_attributes(title: &str) -> WindowAttributes {
    let attrs = WindowAttributes::default()
        .with_title(title)
        .with_inner_size(winit::dpi::LogicalSize::new(SIZE.0, SIZE.1));
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    let attrs = linux::with_app_name(attrs);
    attrs
}

/// The event loop for this platform.
pub fn event_loop() -> Result<EventLoop<()>, Error> {
    #[cfg(target_os = "android")]
    return android::event_loop();
    #[cfg(not(target_os = "android"))]
    EventLoop::new().map_err(|e| Error::Gpu(format!("cannot start the event loop: {e}")))
}
