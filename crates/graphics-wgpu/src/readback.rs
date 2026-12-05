//! Copying a texture back to the CPU as RGBA8 (offscreen renders and
//! `demo --capture`): rows padded to 256 bytes on the GPU, unpadded
//! here; BGRA swapped to RGBA.

use graphics_core::Error;
use graphics_image::{Rgba8, Size, bgra_to_rgba, padded_row_bytes, unpad_rows};

use crate::Gpu;

/// A pending copy of a texture into a mappable buffer.
pub struct Readback {
    buffer: wgpu::Buffer,
    size: Size,
    bgra: bool,
}

impl Readback {
    /// Record a copy of `texture` (8-bit RGBA or BGRA) into `encoder`.
    pub fn record(gpu: &Gpu, texture: &wgpu::Texture, encoder: &mut wgpu::CommandEncoder) -> Self {
        let size = Size::new(texture.width(), texture.height());
        let row = padded_row_bytes(size.width);
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(row) * u64::from(size.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: Some(size.height),
        };
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout,
            },
            extent(size),
        );
        let bgra = matches!(
            texture.format(),
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        Readback { buffer, size, bgra }
    }

    /// Wait for the submitted copy and return its pixels.
    pub fn finish(self, gpu: &Gpu) -> Result<Rgba8, Error> {
        let fail = |e: &dyn std::fmt::Display| Error::Gpu(format!("readback: {e}"));
        let slice = self.buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        wait(gpu)?;
        rx.recv().map_err(|e| fail(&e))?.map_err(|e| fail(&e))?;
        let mut pixels = {
            let view = slice.get_mapped_range().map_err(|e| fail(&e))?;
            unpad_rows(&view, self.size)
        };
        self.buffer.unmap();
        if self.bgra {
            bgra_to_rgba(&mut pixels);
        }
        Rgba8::new(self.size, pixels).map_err(Error::Gpu)
    }
}

pub fn extent(size: Size) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: size.width,
        height: size.height,
        depth_or_array_layers: 1,
    }
}

/// Block until submitted work is done.
pub fn wait(gpu: &Gpu) -> Result<(), Error> {
    let wait = wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    };
    gpu.device
        .poll(wait)
        .map(|_| ())
        .map_err(|e| Error::Gpu(format!("waiting for the GPU: {e}")))
}
