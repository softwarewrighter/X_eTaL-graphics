//! Opening a GPU: an instance for the backend, then its first adapter
//! and a device on it.

use graphics_core::{Backend, Error};

use crate::{Display, Gpu, wgpu_backends};

pub(crate) fn instance(backend: Backend, display: Option<Display>) -> wgpu::Instance {
    let mut desc = match display {
        Some(d) => wgpu::InstanceDescriptor::new_with_display_handle(d),
        None => wgpu::InstanceDescriptor::new_without_display_handle(),
    };
    desc.backends = wgpu_backends(backend);
    wgpu::Instance::new(desc)
}

pub(crate) async fn open(
    instance: wgpu::Instance,
    backend: Backend,
    options: &wgpu::RequestAdapterOptions<'_, '_>,
) -> Result<Gpu, Error> {
    let adapter = instance
        .request_adapter(options)
        .await
        .map_err(|_| Error::NoAdapter(backend))?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .map_err(|e| Error::Gpu(format!("cannot open a {backend} device: {e}")))?;
    Ok(Gpu {
        instance,
        adapter,
        device,
        queue,
        backend,
    })
}
