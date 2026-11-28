//! Offscreen rendering: draw a scene into a texture and read it back.

use std::fmt;
use std::str::FromStr;

use graphics_core::Error;
use graphics_image::{Rgba8, Size, bgra_to_rgba, padded_row_bytes, unpad_rows};

use crate::{Gpu, triangle::Triangle};

/// The color format of offscreen targets (sRGB, as PNGs are).
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// The background every scene clears to.
pub const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.02,
    g: 0.02,
    b: 0.03,
    a: 1.0,
};

/// A scene the renderer can draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Triangle,
}

impl Scene {
    pub const ALL: [Scene; 1] = [Scene::Triangle];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Triangle => "triangle",
        }
    }
}

impl fmt::Display for Scene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Scene {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Scene::ALL
            .into_iter()
            .find(|sc| sc.name() == s)
            .ok_or_else(|| {
                let names: Vec<&str> = Scene::ALL.iter().map(|sc| sc.name()).collect();
                format!("unknown scene '{s}' (valid: {})", names.join(", "))
            })
    }
}

/// The GPU objects for every scene, built once for one color format
/// and shared by offscreen and windowed targets.
pub struct Renderer {
    triangle: Triangle,
}

impl Renderer {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Renderer {
            triangle: Triangle::new(&gpu.device, format),
        }
    }

    /// Clear `view` and draw `scene` into it.
    pub fn encode(
        &self,
        scene: Scene,
        view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        match scene {
            Scene::Triangle => self.triangle.draw(&mut pass),
        }
    }

    /// Draw `scene` into a window's frame and present it.
    pub fn present(&self, gpu: &Gpu, scene: Scene, frame: wgpu::SurfaceTexture) {
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        self.encode(scene, &view, &mut encoder);
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(frame);
    }

    /// Like `present`, and return the presented pixels as RGBA8 (the
    /// surface must allow copies: `WindowSurface::can_capture`).
    pub fn present_captured(
        &self,
        gpu: &Gpu,
        scene: Scene,
        frame: wgpu::SurfaceTexture,
    ) -> Result<Rgba8, Error> {
        let texture = &frame.texture;
        let size = Size::new(texture.width(), texture.height());
        let bgra = matches!(
            texture.format(),
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let view = texture.create_view(&Default::default());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        self.encode(scene, &view, &mut encoder);
        let readback = copy_out(gpu, texture, size, &mut encoder);
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(frame);
        let mut image = read(gpu, &readback, size)?;
        if bgra {
            bgra_to_rgba(&mut image.data);
        }
        Ok(image)
    }
}

/// Render `scene` at `size` without a window and return its pixels.
pub fn render(gpu: &Gpu, scene: Scene, size: Size) -> Result<Rgba8, Error> {
    let texture = target(gpu, size);
    let view = texture.create_view(&Default::default());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    Renderer::new(gpu, FORMAT).encode(scene, &view, &mut encoder);
    let readback = copy_out(gpu, &texture, size, &mut encoder);
    gpu.queue.submit([encoder.finish()]);
    read(gpu, &readback, size)
}

fn target(gpu: &Gpu, size: Size) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen target"),
        size: extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn copy_out(
    gpu: &Gpu,
    texture: &wgpu::Texture,
    size: Size,
    encoder: &mut wgpu::CommandEncoder,
) -> wgpu::Buffer {
    let row = padded_row_bytes(size.width);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(row) * u64::from(size.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(size.height),
            },
        },
        extent(size),
    );
    buffer
}

fn read(gpu: &Gpu, buffer: &wgpu::Buffer, size: Size) -> Result<Rgba8, Error> {
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    gpu.wait()?;
    let mapped = rx
        .recv()
        .map_err(|e| Error::Gpu(format!("readback: {e}")))?;
    mapped.map_err(|e| Error::Gpu(format!("readback: {e}")))?;
    let pixels = {
        let view = slice
            .get_mapped_range()
            .map_err(|e| Error::Gpu(format!("readback: {e}")))?;
        unpad_rows(&view, size)
    };
    buffer.unmap();
    Rgba8::new(size, pixels).map_err(Error::Gpu)
}

fn extent(size: Size) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: size.width,
        height: size.height,
        depth_or_array_layers: 1,
    }
}
