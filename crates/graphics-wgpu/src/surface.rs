//! A window's surface: configuration, resize, vsync, and recovery when
//! the surface is outdated or lost.

use graphics_core::Error;
use graphics_image::Size;

use crate::{Gpu, depth_view};

/// The surface size for a window's inner size; None when minimized.
pub fn surface_size(width: u32, height: u32) -> Option<Size> {
    (width > 0 && height > 0).then_some(Size::new(width, height))
}

/// The present mode for vsync on or off (falling back as wgpu allows).
pub fn present_mode(vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

/// The first sRGB format offered, else the first format.
pub fn pick_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    formats
        .iter()
        .find(|f| f.is_srgb())
        .or(formats.first())
        .copied()
}

/// What the next frame should do.
pub enum Frame {
    /// Draw into this texture, then present it.
    Ready(wgpu::SurfaceTexture),
    /// Skip this frame (timed out or reconfigured); try again now.
    Skip,
    /// The window cannot be seen (minimized, occluded, screen locked):
    /// pause drawing for a while instead of spinning.
    Hidden,
    /// The surface is gone: recreate it from the window.
    Lost,
}

/// A configured surface.
pub struct WindowSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    depth: wgpu::TextureView,
    visible: bool,
}

impl WindowSurface {
    /// Configure `surface` for `gpu` at the window's size.
    pub fn new(
        gpu: &Gpu,
        surface: wgpu::Surface<'static>,
        width: u32,
        height: u32,
        vsync: bool,
    ) -> Result<Self, Error> {
        let caps = surface.get_capabilities(&gpu.adapter);
        let format = pick_format(&caps.formats)
            .ok_or_else(|| Error::Gpu("the surface offers no format for this adapter".into()))?;
        let size = surface_size(width, height).unwrap_or(Size::new(1, 1));
        let copy = caps.usages & wgpu::TextureUsages::COPY_SRC;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | copy,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width,
            height: size.height,
            desired_maximum_frame_latency: 2,
            present_mode: present_mode(vsync),
            alpha_mode: caps
                .alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto),
            view_formats: vec![],
        };
        let depth = depth_view(gpu, size);
        let mut s = WindowSurface {
            surface,
            config,
            depth,
            visible: false,
        };
        s.resize(gpu, width, height);
        Ok(s)
    }

    /// Whether presented frames can be copied out (`--capture`).
    pub fn can_capture(&self) -> bool {
        let rgba8 = matches!(
            self.config.format,
            wgpu::TextureFormat::Rgba8Unorm
                | wgpu::TextureFormat::Rgba8UnormSrgb
                | wgpu::TextureFormat::Bgra8Unorm
                | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        rgba8 && self.config.usage.contains(wgpu::TextureUsages::COPY_SRC)
    }

    /// The depth buffer matching the surface's size.
    pub fn depth(&self) -> &wgpu::TextureView {
        &self.depth
    }

    /// The surface's color format.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// Follow the window's size; a zero size pauses drawing.
    pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        self.visible = match surface_size(width, height) {
            Some(size) => {
                self.config.width = size.width;
                self.config.height = size.height;
                self.surface.configure(&gpu.device, &self.config);
                self.depth = depth_view(gpu, size);
                true
            }
            None => false,
        };
    }

    /// Replace a lost surface with a new one for the same window.
    pub fn recreate(
        &mut self,
        gpu: &Gpu,
        target: impl Into<wgpu::SurfaceTarget<'static>>,
    ) -> Result<(), Error> {
        self.surface = gpu
            .instance
            .create_surface(target)
            .map_err(|e| Error::Gpu(format!("cannot recreate the surface: {e}")))?;
        self.surface.configure(&gpu.device, &self.config);
        Ok(())
    }

    /// The next frame's texture, reconfiguring when it is outdated.
    pub fn frame(&mut self, gpu: &Gpu) -> Frame {
        if !self.visible {
            return Frame::Hidden;
        }
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => Frame::Ready(t),
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                drop(t);
                self.surface.configure(&gpu.device, &self.config);
                Frame::Skip
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&gpu.device, &self.config);
                Frame::Skip
            }
            wgpu::CurrentSurfaceTexture::Lost => Frame::Lost,
            wgpu::CurrentSurfaceTexture::Occluded => Frame::Hidden,
            _ => Frame::Skip,
        }
    }
}
