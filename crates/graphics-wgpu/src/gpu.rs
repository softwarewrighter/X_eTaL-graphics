//! An open GPU: the instance, adapter, device and queue for one
//! backend, headless or compatible with a window's surface.

use graphics_core::{Backend, Error, Platform};

use crate::wgpu_backends;

/// A device on the selected backend.
pub struct Gpu {
    pub(crate) instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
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
        pollster::block_on(open(instance, backend, &options))
    }

    /// Open an adapter that can present to `target` (a window, or a
    /// canvas in a browser), and the surface for it. Async because a
    /// browser cannot block; native callers block on it (pollster).
    pub async fn with_surface(
        requested: Backend,
        display: Option<Display>,
        target: impl Into<wgpu::SurfaceTarget<'static>>,
    ) -> Result<(Gpu, wgpu::Surface<'static>), Error> {
        let backend = Platform::current().resolve(requested)?;
        let instance = instance(backend, display);
        let surface = instance
            .create_surface(target)
            .map_err(|e| Error::Gpu(format!("cannot create a {backend} surface: {e}")))?;
        let options = wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        Ok((open(instance, backend, &options).await?, surface))
    }

    /// The instance, to make a window's surface (on the thread that
    /// owns the window).
    pub fn instance(&self) -> &wgpu::Instance {
        &self.instance
    }

    /// The backend this GPU runs on.
    pub fn backend(&self) -> Backend {
        self.backend
    }

    /// The adapter's name, as `xetal-gfx info` shows it.
    pub fn adapter_name(&self) -> String {
        self.adapter.get_info().name
    }

    /// The adapter's driver, as it names itself (e.g. KosmicKrisp,
    /// MoltenVK); empty when the backend does not say.
    pub fn driver(&self) -> String {
        self.adapter.get_info().driver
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

async fn open(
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
