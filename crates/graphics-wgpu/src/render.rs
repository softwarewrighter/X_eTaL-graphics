//! The renderer: every scene's GPU objects for one color format, drawn
//! into a target (color and depth) that is either an offscreen texture
//! or a window's frame.

use std::fmt;
use std::str::FromStr;

use graphics_core::Error;
use graphics_image::{Rgba8, Size};
use graphics_metrics::FrameCounters;

use crate::Gpu;
use crate::readback::{Readback, extent};
use graphics_scenes::{Cube, Triangle};

/// The color format of offscreen targets (sRGB, as PNGs are).
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

pub use graphics_scenes::DEPTH_FORMAT;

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
    Cube,
}

/// What changes a scene from frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneParams {
    /// The cube's rotation in degrees.
    pub angle_deg: f32,
}

impl Scene {
    pub const ALL: [Scene; 2] = [Scene::Triangle, Scene::Cube];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Triangle => "triangle",
            Scene::Cube => "cube",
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

/// A depth texture's view for targets of `size`.
pub fn depth_view(gpu: &Gpu, size: Size) -> wgpu::TextureView {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        size: extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&Default::default())
}

/// The GPU objects for every scene, built once for one color format
/// and shared by offscreen and windowed targets.
pub struct Renderer {
    triangle: Triangle,
    cube: Cube,
}

impl Renderer {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Renderer {
            triangle: Triangle::new(&gpu.device, format),
            cube: Cube::new(&gpu.device, format),
        }
    }

    /// Upload `scene`'s per-frame data, then clear the target and draw
    /// `scene` into it; returns what the frame cost.
    pub fn encode(
        &self,
        gpu: &Gpu,
        (scene, params): (Scene, SceneParams),
        (color, depth, size): (&wgpu::TextureView, &wgpu::TextureView, Size),
        encoder: &mut wgpu::CommandEncoder,
    ) -> FrameCounters {
        let aspect = size.width as f32 / size.height as f32;
        let uploaded = match scene {
            Scene::Triangle => FrameCounters::default(),
            Scene::Cube => self.cube.update(&gpu.queue, params.angle_deg, aspect),
        };
        let mut pass = begin(encoder, color, depth);
        let drawn = match scene {
            Scene::Triangle => self.triangle.draw(&mut pass),
            Scene::Cube => self.cube.draw(&mut pass),
        };
        FrameCounters {
            draw_calls: drawn.draw_calls,
            bytes_uploaded: uploaded.bytes_uploaded,
        }
    }

    /// Draw into a window's frame and present it; with `capture`, also
    /// return the presented pixels.
    pub fn present(
        &self,
        gpu: &Gpu,
        scene: (Scene, SceneParams),
        (frame, depth): (wgpu::SurfaceTexture, &wgpu::TextureView),
        capture: bool,
    ) -> Result<(FrameCounters, Option<Rgba8>), Error> {
        let texture = &frame.texture;
        let size = Size::new(texture.width(), texture.height());
        let view = texture.create_view(&Default::default());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let counters = self.encode(gpu, scene, (&view, depth, size), &mut encoder);
        let readback = capture.then(|| Readback::record(gpu, texture, &mut encoder));
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(frame);
        let image = readback.map(|r| r.finish(gpu)).transpose()?;
        Ok((counters, image))
    }
}

/// Render `scene` at `size` without a window and return its pixels.
pub fn render(gpu: &Gpu, scene: Scene, size: Size, params: SceneParams) -> Result<Rgba8, Error> {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen target"),
        size: extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let depth = depth_view(gpu, size);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let renderer = Renderer::new(gpu, FORMAT);
    renderer.encode(gpu, (scene, params), (&view, &depth, size), &mut encoder);
    let readback = Readback::record(gpu, &texture, &mut encoder);
    gpu.queue.submit([encoder.finish()]);
    readback.finish(gpu)
}

fn begin<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    color: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: color,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(CLEAR),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}
