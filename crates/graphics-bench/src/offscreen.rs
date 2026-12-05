//! A case drawn offscreen: each frame encoded, submitted and waited
//! for, so a frame's time is the CPU's work and the GPU's together.

use std::time::Instant;

use graphics_core::Error;
use graphics_image::Size;
use graphics_metrics::{FrameStats, Report};
use graphics_wgpu::{FORMAT, Gpu, Renderer, depth_view, extent, wait};

use crate::Case;

/// Frames drawn before measuring (pipelines warm, the field made).
const WARMUP: u64 = 10;

/// Draw `case` at `size` for `frames` frames after a warmup; their
/// timing and per-frame counters.
pub fn offscreen(
    gpu: &Gpu,
    renderer: &mut Renderer,
    case: Case,
    (size, frames): (Size, u32),
) -> Result<Report, Error> {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench target"),
        size: extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let depth = depth_view(gpu, size);
    let frames = frames.max(1);
    let mut stats = FrameStats::with_capacity(frames as usize);
    let (mut draws, mut bytes) = (0u64, 0u64);
    for frame in 0..WARMUP + u64::from(frames) {
        let start = Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let scene = (case.scene, case.params(frame));
        let cost = renderer.encode(gpu, scene, (&view, &depth, size), &mut encoder);
        gpu.queue.submit([encoder.finish()]);
        wait(gpu)?;
        if frame >= WARMUP {
            stats.push(start.elapsed());
            draws += u64::from(cost.draw_calls);
            bytes += cost.bytes_uploaded;
        }
    }
    let timing = stats
        .summary()
        .ok_or_else(|| Error::Gpu("no frames measured".to_string()))?;
    Ok(Report {
        timing,
        draw_calls_per_frame: draws as f64 / f64::from(frames),
        bytes_uploaded_per_frame: bytes as f64 / f64::from(frames),
    })
}
