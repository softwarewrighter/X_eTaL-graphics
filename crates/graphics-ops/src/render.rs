//! Offscreen targets, and drawing a frame into one: each item's
//! camera uniforms uploaded, one pass, submitted; read back on request.

use graphics_core::Error;
use graphics_ids::{IdError, Kind};
use graphics_image::{Rgba8, Size};
use graphics_instanced::{Instances, Rig};
use graphics_metrics::FrameCounters;
use graphics_scenes::{Filter, LitMesh, Sprites, Triangle};
use graphics_wgpu::{CLEAR, FORMAT, Gpu, Readback, depth_view, extent};

use crate::Graphics;
use crate::graphics::Mesh;
use crate::present::Window;

pub(crate) struct Target {
    texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    /// The samples a frame draws into, resolved into `view`.
    samples: wgpu::TextureView,
    depth: wgpu::TextureView,
    pub(crate) size: Size,
    /// The window each frame is shown in, if any.
    pub(crate) window: Option<Window>,
}

/// One thing a frame draws.
enum Item<'a> {
    Flat(&'a Triangle),
    Lit(&'a LitMesh, &'static str),
    Sprites(&'a Sprites),
    Instances(&'a Instances),
    Tree(&'a Rig),
}

impl Target {
    pub(crate) fn new(gpu: &Gpu, (width, height): (i64, i64)) -> Result<Target, String> {
        let most = i64::from(gpu.device.limits().max_texture_dimension_2d);
        if !(1..=most).contains(&width) || !(1..=most).contains(&height) {
            return Err(format!(
                "target size {width}x{height}: both must be at least 1 (at most {most})"
            ));
        }
        let size = Size::new(width as u32, height as u32);
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("target"),
            size: extent(size),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let depth = depth_view(gpu, size);
        Ok(Target {
            texture,
            view,
            samples: graphics_targets::attachment(&gpu.device, size, FORMAT),
            depth,
            size,
            window: None,
        })
    }
}

impl Graphics {
    /// Clear `target` and draw `items` (meshes, grids, sprites, sets of
    /// instances, trees) in order, lit ones seen through `camera` (0: none, for flat items).
    pub fn scene_render(&mut self, target: i64, camera: i64, items: &[i64]) -> Result<(), String> {
        let t = self.targets.get(target).map_err(|e| e.to_string())?;
        let camera = match camera {
            0 => None,
            id => Some(self.cameras.get(id).map_err(|e| e.to_string())?),
        };
        let items = items
            .iter()
            .map(|&id| self.item(id))
            .collect::<Result<Vec<_>, _>>()?;
        let aspect = t.size.width as f32 / t.size.height as f32;
        let mut cost = FrameCounters {
            draw_calls: 0,
            bytes_uploaded: self.pending,
        };
        for item in &items {
            let uniforms = match (item, camera) {
                (Item::Flat(_), _) => continue,
                (Item::Lit(_, what), None) => return Err(needs_camera(what)),
                (Item::Sprites(_), None) => return Err(needs_camera("sprites item")),
                (Item::Instances(_), None) => return Err(needs_camera("set of instances")),
                (Item::Tree(_), None) => return Err(needs_camera("tree")),
                (_, Some(c)) => c.uniforms(aspect),
            };
            let queue = &self.gpu.queue;
            cost.bytes_uploaded += match item {
                Item::Lit(mesh, _) => mesh.update(queue, &uniforms),
                Item::Sprites(s) => s.update(queue, &uniforms),
                Item::Instances(i) => i.update(queue, &uniforms),
                Item::Tree(t) => t.sets.iter().fold(FrameCounters::default(), |a, s| {
                    let b = s.update(queue, &uniforms);
                    FrameCounters {
                        draw_calls: 0,
                        bytes_uploaded: a.bytes_uploaded + b.bytes_uploaded,
                    }
                }),
                Item::Flat(_) => FrameCounters::default(),
            }
            .bytes_uploaded;
        }
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        cost.draw_calls = draw(&mut encoder, t, &items);
        self.gpu.queue.submit([encoder.finish()]);
        self.frames += 1;
        self.pending = 0;
        self.last = cost;
        self.show(target)
    }

    /// The pixels of `target`'s last frame.
    pub fn target_read(&self, target: i64) -> Result<Rgba8, String> {
        let t = self.targets.get(target).map_err(|e| e.to_string())?;
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let readback = Readback::record(&self.gpu, &t.texture, &mut encoder);
        self.gpu.queue.submit([encoder.finish()]);
        readback.finish(&self.gpu).map_err(|e: Error| e.to_string())
    }

    /// The drawable `id` names.
    fn item(&self, id: i64) -> Result<Item<'_>, String> {
        let text = |e: IdError| e.to_string();
        match Kind::of(id) {
            Some(Kind::Mesh) => Ok(match self.meshes.get(id).map_err(text)? {
                Mesh::Flat(flat) => Item::Flat(flat),
                Mesh::Lit(lit) => Item::Lit(lit, "lit mesh"),
            }),
            Some(Kind::Grid) => Ok(Item::Lit(&self.grids.get(id).map_err(text)?.1, "grid")),
            Some(Kind::Sprites) => Ok(Item::Sprites(self.sprites.get(id).map_err(text)?)),
            Some(Kind::Instances) => Ok(Item::Instances(self.instances.get(id).map_err(text)?)),
            Some(Kind::Tree) => Ok(Item::Tree(self.trees.get(id).map_err(text)?)),
            Some(kind) => Err(format!("id {id} is a {kind}, which cannot be drawn")),
            None => Err(text(IdError::NotAnId(id))),
        }
    }
}

fn needs_camera(what: &str) -> String {
    format!("a {what} needs a camera (camera id 0 is none)")
}

/// One pass: clear, then each item; the draw calls it made.
fn draw(encoder: &mut wgpu::CommandEncoder, t: &Target, items: &[Item<'_>]) -> u32 {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("operations pass"),
        color_attachments: &[Some(graphics_targets::color(&t.samples, &t.view, CLEAR))],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &t.depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    });
    let filter = Filter::Linear;
    items
        .iter()
        .map(|item| match item {
            Item::Flat(flat) => flat.draw(&mut pass),
            Item::Lit(mesh, _) => mesh.draw(&mut pass, filter),
            Item::Sprites(s) => s.draw(&mut pass, filter),
            Item::Instances(i) => i.draw(&mut pass, filter),
            Item::Tree(t) => t.draw(&mut pass, filter),
        })
        .map(|c| c.draw_calls)
        .sum()
}
