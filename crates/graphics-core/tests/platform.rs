//! Which backends each platform offers, and resolving a request (plan P3, P5).

use graphics_core::{Backend, Error, Platform};

#[test]
fn macos_offers_metal_first_then_vulkan() {
    assert_eq!(
        Platform::MacOs.backends(),
        [Backend::Metal, Backend::Vulkan]
    );
}

#[test]
fn linux_offers_vulkan_first_then_gl() {
    assert_eq!(Platform::Linux.backends(), [Backend::Vulkan, Backend::Gl]);
}

#[test]
fn windows_offers_dx12_first() {
    assert_eq!(
        Platform::Windows.backends(),
        [Backend::Dx12, Backend::Vulkan, Backend::Gl]
    );
}

#[test]
fn android_offers_vulkan_first_then_gl() {
    assert_eq!(Platform::Android.backends(), [Backend::Vulkan, Backend::Gl]);
}

#[test]
fn web_offers_webgpu_only() {
    assert_eq!(Platform::Web.backends(), [Backend::WebGpu]);
}

#[test]
fn metal_is_unavailable_on_linux() {
    assert!(!Platform::Linux.offers(Backend::Metal));
}

#[test]
fn dx12_is_offered_only_on_windows() {
    for p in Platform::ALL {
        assert_eq!(p.offers(Backend::Dx12), p == Platform::Windows, "{p}");
    }
}

#[test]
fn auto_is_never_listed_but_always_resolves_to_the_primary() {
    for p in Platform::ALL {
        assert!(!p.offers(Backend::Auto), "{p}");
        assert_eq!(p.resolve(Backend::Auto), Ok(p.primary()), "{p}");
        assert_eq!(p.primary(), p.backends()[0], "{p}");
    }
}

#[test]
fn an_offered_backend_resolves_to_itself() {
    assert_eq!(
        Platform::MacOs.resolve(Backend::Vulkan),
        Ok(Backend::Vulkan)
    );
}

#[test]
fn an_unavailable_backend_is_an_error_naming_the_available_ones() {
    let err = Platform::Linux.resolve(Backend::Metal).unwrap_err();
    assert_eq!(
        err,
        Error::Unavailable {
            backend: Backend::Metal,
            platform: Platform::Linux
        }
    );
    assert_eq!(
        err.to_string(),
        "backend 'metal' is not available on linux (available: vulkan, gl)"
    );
}

#[test]
fn the_current_platform_matches_the_build_target() {
    let expected = if cfg!(target_os = "macos") {
        Platform::MacOs
    } else if cfg!(target_os = "android") {
        Platform::Android
    } else if cfg!(target_os = "windows") {
        Platform::Windows
    } else if cfg!(target_arch = "wasm32") {
        Platform::Web
    } else {
        Platform::Linux
    };
    assert_eq!(Platform::current(), expected);
}

#[test]
fn platform_names_print() {
    let names: Vec<String> = Platform::ALL.iter().map(|p| p.to_string()).collect();
    assert_eq!(names, ["macos", "linux", "windows", "android", "web"]);
}
