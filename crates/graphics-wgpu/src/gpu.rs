//! An open GPU: the adapter, device and queue for one backend.

use graphics_core::{Backend, Error, Platform};

use crate::wgpu_backends;

/// A device on the selected backend, with no surface (headless).
pub struct Gpu {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    backend: Backend,
}

impl Gpu {
    /// Open the first adapter of `requested` on this platform: an
    /// unavailable backend is refused (P5), no adapter is NoAdapter.
    pub fn new(requested: Backend) -> Result<Gpu, Error> {
        let backend = Platform::current().resolve(requested)?;
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu_backends(backend);
        let instance = wgpu::Instance::new(desc);
        let options = wgpu::RequestAdapterOptions::default();
        let adapter = pollster::block_on(instance.request_adapter(&options))
            .map_err(|_| Error::NoAdapter(backend))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| Error::Gpu(format!("cannot open a {backend} device: {e}")))?;
        Ok(Gpu {
            device,
            queue,
            backend,
        })
    }

    /// The backend this GPU runs on.
    pub fn backend(&self) -> Backend {
        self.backend
    }

    /// Block until submitted work is done.
    pub(crate) fn wait(&self) -> Result<(), Error> {
        let wait = wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        };
        self.device
            .poll(wait)
            .map(|_| ())
            .map_err(|e| Error::Gpu(format!("waiting for the GPU: {e}")))
    }
}
