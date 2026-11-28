//! Adapter discovery: every adapter wgpu finds for a backend.

use graphics_core::{AdapterReport, Backend, Error, InfoReport, Platform};

use crate::convert::{capabilities_of, device_type_name};
use crate::wgpu_backends;

/// Reports for every adapter of `backends` (none if empty).
pub fn probe_backends(backends: wgpu::Backends) -> Vec<AdapterReport> {
    if backends.is_empty() {
        return Vec::new();
    }
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = backends;
    let instance = wgpu::Instance::new(desc);
    let adapters = pollster::block_on(instance.enumerate_adapters(backends));
    adapters.iter().map(report_of).collect()
}

/// The info report for a request on this platform: an unavailable
/// backend is refused (P5); an offered one with no adapter is an error.
pub fn probe(requested: Backend) -> Result<InfoReport, Error> {
    let platform = Platform::current();
    let backend = platform.resolve(requested)?;
    let adapters = probe_backends(wgpu_backends(backend));
    if adapters.is_empty() {
        return Err(Error::NoAdapter(backend));
    }
    Ok(InfoReport::new(
        platform.name(),
        requested.name(),
        backend.name(),
        adapters,
    ))
}

fn report_of(adapter: &wgpu::Adapter) -> AdapterReport {
    let info = adapter.get_info();
    AdapterReport::new(
        info.name,
        info.backend.to_str().to_string(),
        device_type_name(info.device_type).to_string(),
        (info.driver, info.driver_info),
        (info.vendor, info.device),
        capabilities_of(adapter),
    )
}
