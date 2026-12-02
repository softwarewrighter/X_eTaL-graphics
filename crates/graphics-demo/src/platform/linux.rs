//! Linux (Wayland and X11): the application name window managers group
//! and match windows by.

use winit::platform::{wayland::WindowAttributesExtWayland, x11::WindowAttributesExtX11};
use winit::window::WindowAttributes;

const APP: &str = "xetal-gfx";

/// Name the window for both Wayland (app id) and X11 (WM_CLASS); winit
/// uses whichever display server it connects to.
pub fn with_app_name(attrs: WindowAttributes) -> WindowAttributes {
    let attrs = WindowAttributesExtWayland::with_name(attrs, APP, APP);
    WindowAttributesExtX11::with_name(attrs, APP, APP)
}
