//! Backend selection: our names to wgpu's backend sets.

use graphics_core::{Backend, Platform};

/// The wgpu backends to ask for. `Auto` is the current platform's
/// primary backend alone, so wgpu never falls back silently (P5).
pub fn wgpu_backends(backend: Backend) -> wgpu::Backends {
    match backend {
        Backend::Auto => wgpu_backends(Platform::current().primary()),
        Backend::Metal => wgpu::Backends::METAL,
        Backend::Vulkan => wgpu::Backends::VULKAN,
        Backend::Dx12 => wgpu::Backends::DX12,
        Backend::Gl => wgpu::Backends::GL,
        Backend::WebGpu => wgpu::Backends::BROWSER_WEBGPU,
    }
}
