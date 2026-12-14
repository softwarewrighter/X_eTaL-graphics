//! Offscreen targets, and drawing a frame into one: each item's
//! camera uniforms uploaded, its shadows drawn (when its lights cast
//! any), one pass in HDR (opaque things in the order given, then
//! translucent ones the farthest first), finished into the target by
//! its settings (copied as it is without any), submitted; read back on
//! request.

use graphics_core::Error;
use graphics_draw::{Item, cast, ordered, update_all};
use graphics_ids::{IdError, Kind};
use graphics_image::{Rgba8, Size};
use graphics_lights::Lights;
use graphics_math::CameraUniforms;
use graphics_metrics::FrameCounters;
use graphics_post::{Attachments, Post, Settings};
use graphics_scenes::Filter;
use graphics_wgpu::{CLEAR, FORMAT, Gpu, Readback, extent};

use crate::Graphics;
use crate::graphics::Mesh;
use crate::present::Window;

pub(crate) struct Target {
    texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    /// What a frame is drawn into (in HDR), finished into `view`.
    drawn: Attachments,
    /// How its frames are finished (None: copied as they are).
    pub(crate) settings: Option<Settings>,
    pub(crate) size: Size,
    /// The window each frame is shown in, if any.
    pub(crate) window: Option<Window>,
}

impl Target {
    pub(crate) fn new(
        (gpu, post): (&Gpu, &Post),
        (width, height): (i64, i64),
    ) -> Result<Target, String> {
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
        Ok(Target {
            texture,
            view,
            drawn: Attachments::new(&gpu.device, post, size),
            settings: None,
            size,
            window: None,
        })
    }
}

impl Graphics {
    /// Clear `target` and draw `items` (meshes, grids, sprites, sets of
    /// instances, trees): opaque ones in order, then translucent ones the
    /// farthest first; lit ones seen through `camera` (0: none, for flat
    /// items).
    pub fn scene_render(&mut self, target: i64, camera: i64, items: &[i64]) -> Result<(), String> {
        let text = |e: IdError| e.to_string();
        let size = self.targets.get(target).map_err(text)?.size;
        let camera = match camera {
            0 => None,
            id => Some(*self.cameras.get(id).map_err(text)?),
        };
        let aspect = size.width as f32 / size.height as f32;
        let background = [CLEAR.r, CLEAR.g, CLEAR.b].map(|c| c as f32);
        let uniforms = camera.map(|c| c.uniforms(aspect, background));
        let (lights, sent) = self.frame_lights(items, uniforms.as_ref())?;
        let mut drawn = Vec::new();
        for &id in items {
            drawn.extend(self.item(id)?);
        }
        let mut cost = FrameCounters {
            draw_calls: 0,
            bytes_uploaded: self.pending + sent,
        };
        cost.bytes_uploaded += update_all(&drawn, &self.gpu.queue, uniforms.as_ref())?;
        let lights = match lights {
            Some(id) => self.stage.lights.get(id).map_err(text)?,
            None => &self.stage.none,
        };
        let eye = uniforms.map_or([0.0; 3], |u| [u.eye[0], u.eye[1], u.eye[2]]);
        let t = self.targets.get(target).map_err(text)?;
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let shadows = cast(&self.stage.shadows, &mut encoder, lights, &drawn).draw_calls;
        cost.draw_calls = shadows + draw(&mut encoder, t, (&ordered(&drawn, eye), lights));
        let finish = (t.settings, uniforms.as_ref());
        let post =
            self.stage
                .post
                .finish((&self.gpu.queue, &mut encoder), (&t.drawn, &t.view), finish);
        cost.draw_calls += post.draw_calls;
        cost.bytes_uploaded += post.bytes_uploaded;
        self.gpu.queue.submit([encoder.finish()]);
        self.frames += 1;
        self.pending = 0;
        self.last = cost;
        self.show(target)
    }

    /// The set of lights `items` lists (at most one), its cluster lists
    /// made for `camera`: its id and the bytes sent.
    fn frame_lights(
        &mut self,
        items: &[i64],
        camera: Option<&CameraUniforms>,
    ) -> Result<(Option<i64>, u64), String> {
        let listed: Vec<i64> = items
            .iter()
            .copied()
            .filter(|&id| Kind::of(id) == Some(Kind::Lights))
            .collect();
        let id = match listed[..] {
            [] => return Ok((None, 0)),
            [id] => id,
            _ => {
                return Err(format!(
                    "a frame lists at most one set of lights ({} listed)",
                    listed.len()
                ));
            }
        };
        let camera = camera.ok_or("a set of lights needs a camera (camera id 0 is none)")?;
        let lights = self.stage.lights.get_mut(id).map_err(|e| e.to_string())?;
        let sent = lights
            .update(&self.gpu.device, &self.gpu.queue, camera)
            .bytes_uploaded;
        Ok((Some(id), sent))
    }

    /// Finish `target`'s frames from now on by 3 Floats: exposure,
    /// bloom, ambient occlusion (graphics-post's Settings): the id.
    pub fn target_post(&mut self, target: i64, row: &[f64]) -> Result<i64, String> {
        let settings = Settings::of(row)?;
        self.targets
            .get_mut(target)
            .map_err(|e| e.to_string())?
            .settings = Some(settings);
        Ok(target)
    }

    /// The pixels of `target`'s last frame.
    pub fn target_read(&self, target: i64) -> Result<Rgba8, String> {
        let t = self.targets.get(target).map_err(|e| e.to_string())?;
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let readback = Readback::record(&self.gpu, &t.texture, &mut encoder);
        self.gpu.queue.submit([encoder.finish()]);
        readback.finish(&self.gpu).map_err(|e: Error| e.to_string())
    }

    /// The drawables `id` names (a tree's sets, one each).
    fn item(&self, id: i64) -> Result<Vec<Item<'_>>, String> {
        let text = |e: IdError| e.to_string();
        match Kind::of(id) {
            Some(Kind::Mesh) => Ok(vec![match self.meshes.get(id).map_err(text)? {
                Mesh::Flat(flat) => Item::Flat(flat),
                Mesh::Lit(lit) => Item::Lit(lit, "lit mesh"),
            }]),
            Some(Kind::Grid) => Ok(vec![Item::Lit(
                &self.grids.get(id).map_err(text)?.1,
                "grid",
            )]),
            Some(Kind::Sprites) => Ok(vec![Item::Sprites(self.sprites.get(id).map_err(text)?)]),
            Some(Kind::Instances) => Ok(vec![Item::Instances(
                self.instances.get(id).map_err(text)?,
                "set of instances",
            )]),
            Some(Kind::Tree) => Ok(Item::tree(self.trees.get(id).map_err(text)?)),
            // the frame's lights, bound rather than drawn
            Some(Kind::Lights) => Ok(Vec::new()),
            Some(Kind::Sky) => Ok(vec![Item::Sky(self.stage.skies.get(id).map_err(text)?)]),
            Some(Kind::Spray) => Ok(vec![Item::Spray(self.stage.sprays.get(id).map_err(text)?)]),
            Some(kind) => Err(format!("id {id} is a {kind}, which cannot be drawn")),
            None => Err(text(IdError::NotAnId(id))),
        }
    }
}

/// One pass into `t`'s HDR attachments: clear, bind the lights, then
/// each item; the draw calls it made.
fn draw(
    encoder: &mut wgpu::CommandEncoder,
    t: &Target,
    (items, lights): (&[&Item<'_>], &Lights),
) -> u32 {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("operations pass"),
        color_attachments: &[Some(t.drawn.color(CLEAR))],
        depth_stencil_attachment: Some(t.drawn.depth()),
        ..Default::default()
    });
    lights.bind(&mut pass);
    let filter = Filter::Linear;
    items
        .iter()
        .map(|item| item.draw(&mut pass, filter).draw_calls)
        .sum()
}
