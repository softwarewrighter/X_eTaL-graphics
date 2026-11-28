//! An open GPU: the instance, adapter, device and queue for one
//! backend, headless or compatible with a window's surface.

use graphics_core::{Backend, Error, Platform};

use crate::wgpu_backends;

/// A device on the selected backend.
pub struct Gpu {
    pub(crate) instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    backend: Backend,
}

/// A display connection wgpu may keep (winit's OwnedDisplayHandle).
pub type Display = Box<dyn wgpu::wgt::WgpuHasDisplayHandle>;

impl Gpu {
    /// Open the first adapter of `requested` with no surface: an
    /// unavailable backend is refused (P5), no adapter is NoAdapter.
    pub fn new(requested: Backend) -> Result<Gpu, Error> {
        let backend = Platform::current().resolve(requested)?;
        let instance = instance(backend, None);
        let options = wgpu::RequestAdapterOptions::default();
        open(instance, backend, &options)
    }

    /// Open an adapter that can present to `target` (a window), and
    /// the surface for it.
    pub fn with_surface(
        requested: Backend,
        display: Display,
        target: impl Into<wgpu::SurfaceTarget<'static>>,
    ) -> Result<(Gpu, wgpu::Surface<'static>), Error> {
        let backend = Platform::current().resolve(requested)?;
        let instance = instance(backend, Some(display));
        let surface = instance
            .create_surface(target)
            .map_err(|e| Error::Gpu(format!("cannot create a {backend} surface: {e}")))?;
        let options = wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        Ok((open(instance, backend, &options)?, surface))
    }

    /// The backend this GPU runs on.
    pub fn backend(&self) -> Backend {
        self.backend
    }

    /// The adapter's name, as `xetal-gfx info` shows it.
    pub fn adapter_name(&self) -> String {
        self.adapter.get_info().name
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

fn instance(backend: Backend, display: Option<Display>) -> wgpu::Instance {
    let mut desc = match display {
        Some(d) => wgpu::InstanceDescriptor::new_with_display_handle(d),
        None => wgpu::InstanceDescriptor::new_without_display_handle(),
    };
    desc.backends = wgpu_backends(backend);
    wgpu::Instance::new(desc)
}

fn open(
    instance: wgpu::Instance,
    backend: Backend,
    options: &wgpu::RequestAdapterOptions<'_, '_>,
) -> Result<Gpu, Error> {
    let adapter = pollster::block_on(instance.request_adapter(options))
        .map_err(|_| Error::NoAdapter(backend))?;
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|e| Error::Gpu(format!("cannot open a {backend} device: {e}")))?;
    Ok(Gpu {
        instance,
        adapter,
        device,
        queue,
        backend,
    })
}
