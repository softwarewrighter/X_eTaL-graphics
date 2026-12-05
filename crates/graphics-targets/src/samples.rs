//! Multisampled attachments and the state pipelines draw them with.

use graphics_image::Size;

/// Samples a pixel in every pass.
pub const SAMPLES: u32 = 4;

/// The depth format of every target scenes draw into.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The multisample state of every scene pipeline.
pub fn multisample() -> wgpu::MultisampleState {
    wgpu::MultisampleState {
        count: SAMPLES,
        ..Default::default()
    }
}

/// A multisampled attachment of `size` and `format`, used only within
/// a pass (its samples are resolved or discarded at the end).
pub fn attachment(
    device: &wgpu::Device,
    size: Size,
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("multisampled attachment"),
        size: wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: SAMPLES,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&Default::default())
}

/// The color attachment of a pass: `samples` cleared to `clear`, drawn
/// into, and resolved into `target` at the end.
pub fn color<'a>(
    samples: &'a wgpu::TextureView,
    target: &'a wgpu::TextureView,
    clear: wgpu::Color,
) -> wgpu::RenderPassColorAttachment<'a> {
    wgpu::RenderPassColorAttachment {
        view: samples,
        depth_slice: None,
        resolve_target: Some(target),
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(clear),
            store: wgpu::StoreOp::Discard,
        },
    }
}

/// A multisampled color attachment kept for targets of one size at a
/// time (a window's, as it resizes), made again when the size changes.
pub struct Multisampled {
    format: wgpu::TextureFormat,
    kept: Option<(Size, wgpu::TextureView)>,
}

impl Multisampled {
    pub fn new(format: wgpu::TextureFormat) -> Self {
        Multisampled { format, kept: None }
    }

    /// The attachment for targets of `size`.
    pub fn view(&mut self, device: &wgpu::Device, size: Size) -> wgpu::TextureView {
        match &self.kept {
            Some((kept, view)) if *kept == size => view.clone(),
            _ => {
                let view = attachment(device, size, self.format);
                self.kept = Some((size, view.clone()));
                view
            }
        }
    }
}
