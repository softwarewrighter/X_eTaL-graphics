//! Our backend names to wgpu's backend sets.

use graphics_core::{Backend, Platform};
use graphics_wgpu::wgpu_backends;

#[test]
fn each_real_backend_maps_to_exactly_one_wgpu_backend() {
    assert_eq!(wgpu_backends(Backend::Metal), wgpu::Backends::METAL);
    assert_eq!(wgpu_backends(Backend::Vulkan), wgpu::Backends::VULKAN);
    assert_eq!(wgpu_backends(Backend::Dx12), wgpu::Backends::DX12);
    assert_eq!(wgpu_backends(Backend::Gl), wgpu::Backends::GL);
    assert_eq!(
        wgpu_backends(Backend::WebGpu),
        wgpu::Backends::BROWSER_WEBGPU
    );
}

#[test]
fn auto_maps_to_this_platforms_primary_only() {
    let primary = wgpu_backends(Platform::current().primary());
    assert_eq!(wgpu_backends(Backend::Auto), primary);
}
