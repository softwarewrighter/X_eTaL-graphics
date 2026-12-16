//! The renderer: every scene's GPU objects for one color format, drawn
//! into a target (color and depth) that is either an offscreen texture
//! or a window's frame.

use graphics_core::Error;
use graphics_image::{Rgba8, Size};
use graphics_metrics::FrameCounters;
use graphics_post::{Attachments, Post};

use crate::Gpu;
use crate::readback::{Readback, extent};
use graphics_instanced::Field;
use graphics_lights::Lights;
use graphics_math::{CameraUniforms, blocks_mesh, cube_mesh, grid_mesh, walk_blocks};
use graphics_room_scene::RoomScene;
use graphics_scenes::{LitMesh, Materials, Scene, SceneParams, Sprites, Triangle};
use graphics_targets::Multisampled;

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

/// The fog's color: the background's, so far walls fade into it.
const FOG: [f32; 3] = [CLEAR.r as f32, CLEAR.g as f32, CLEAR.b as f32];
/// How thick the maze's fog is: light falls to a third by 9 meters.
const MAZE_FOG: f32 = 0.12;

/// A depth view for targets of `size` (multisampled, as every pass is).
pub fn depth_view(gpu: &Gpu, size: Size) -> wgpu::TextureView {
    graphics_targets::attachment(&gpu.device, size, DEPTH_FORMAT)
}

/// The GPU objects for every scene, built once for one color format
/// and shared by offscreen and windowed targets.
pub struct Renderer {
    triangle: Triangle,
    cube: LitMesh,
    walk: LitMesh,
    maze: LitMesh,
    maze_sprites: Sprites,
    field: Field,
    /// No point lights (the lit shaders' group 1).
    lights: Lights,
    /// The rooms scene (built from tested files in levels/; None only
    /// if they were broken).
    rooms: Option<RoomScene>,
    /// The samples each pass draws into, resolved into its target.
    samples: Multisampled,
    /// What finishes the rooms' frames (drawn in HDR) into the target.
    post: Post,
    /// What the rooms' last frame was drawn into (its size's).
    drawn: Option<Attachments>,
    /// The color format the scenes' pipelines render to.
    format: wgpu::TextureFormat,
}

impl Renderer {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let materials = Materials::new(&gpu.device, &gpu.queue);
        let target = (&gpu.device, format);
        let walk = blocks_mesh(&walk_blocks());
        // the shipped map is tested to parse and to fit 16-bit indices
        let level = Scene::Maze.level();
        let maze = level
            .as_ref()
            .map(|l| grid_mesh(&l.grid).unwrap_or_default());
        let sprites = level.map(|l| l.sprites).unwrap_or_default();
        let cube = LitMesh::new(target, "cube", cube_mesh(), (&materials, None));
        Renderer {
            triangle: Triangle::new(&gpu.device, format),
            field: Field::new((&gpu.device, &gpu.queue, format), (&cube, &materials), FOG),
            cube,
            walk: LitMesh::new(target, "walk", walk, (&materials, None)),
            maze: LitMesh::new(target, "maze", maze.unwrap_or_default(), (&materials, None)),
            maze_sprites: Sprites::new((&gpu.device, &gpu.queue, format), &sprites),
            lights: Lights::new(&gpu.device),
            rooms: RoomScene::new((&gpu.device, &gpu.queue), &materials).ok(),
            samples: Multisampled::new(format),
            post: Post::new(&gpu.device, format),
            drawn: None,
            format,
        }
    }

    /// Upload `scene`'s per-frame data, then clear the target and draw
    /// `scene` into it (multisampled, resolved into `color`); returns
    /// what the frame cost.
    pub fn encode(
        &mut self,
        gpu: &Gpu,
        (scene, params): (Scene, SceneParams),
        (color, depth, size): (&wgpu::TextureView, &wgpu::TextureView, Size),
        encoder: &mut wgpu::CommandEncoder,
    ) -> FrameCounters {
        if scene == Scene::Rooms {
            return self.encode_rooms(gpu, params, (color, depth, size), encoder);
        }
        let aspect = size.width as f32 / size.height as f32;
        let first_person = params.camera.uniforms(aspect);
        let lit = match scene {
            Scene::Triangle => None,
            Scene::Cube => Some((&self.cube, CameraUniforms::cube(params.angle_deg, aspect))),
            Scene::Walk => Some((&self.walk, first_person)),
            Scene::Maze => Some((&self.maze, first_person.with_fog(FOG, MAZE_FOG))),
            Scene::Instancing | Scene::Rooms => None,
        };
        let sprites = (scene == Scene::Maze).then_some(&self.maze_sprites);
        let mut uploaded = match scene {
            Scene::Instancing => {
                let gpu = (&gpu.device, &gpu.queue);
                self.field.update(gpu, params.field, aspect).bytes_uploaded
            }
            _ => 0,
        };
        if let Some((mesh, camera)) = &lit {
            uploaded += mesh.update(&gpu.queue, camera).bytes_uploaded;
            if let Some(sprites) = sprites {
                uploaded += sprites.update(&gpu.queue, camera).bytes_uploaded;
            }
        }
        let samples = self.samples.view(&gpu.device, size);
        let mut pass = begin(encoder, (&samples, color), depth);
        self.lights.bind(&mut pass);
        let mut draw_calls = match (&lit, scene) {
            (Some((mesh, _)), _) => mesh.draw(&mut pass, params.filter).draw_calls,
            (None, Scene::Instancing) => self.field.draw(&mut pass, params.filter).draw_calls,
            (None, _) => self.triangle.draw(&mut pass).draw_calls,
        };
        if let Some(sprites) = sprites {
            draw_calls += sprites.draw(&mut pass, params.filter).draw_calls;
        }
        FrameCounters {
            draw_calls,
            bytes_uploaded: uploaded,
        }
    }

    /// The rooms scene at `params`' time with its lights, as `encode`:
    /// drawn in HDR (into its own depth), then finished into `color`.
    fn encode_rooms(
        &mut self,
        gpu: &Gpu,
        params: SceneParams,
        (color, _, size): (&wgpu::TextureView, &wgpu::TextureView, Size),
        encoder: &mut wgpu::CommandEncoder,
    ) -> FrameCounters {
        let camera = params
            .camera
            .uniforms(size.width as f32 / size.height as f32);
        let Some(rooms) = &mut self.rooms else {
            return FrameCounters::default();
        };
        let p = params.rooms;
        let moved = (p.lights, p.time, (p.shadows, p.finished));
        let sent = rooms.update((&gpu.device, &gpu.queue), moved, &camera);
        let shadows = rooms.cast(encoder).draw_calls;
        if self.drawn.as_ref().is_none_or(|d| d.size != size) {
            self.drawn = Some(Attachments::new(&gpu.device, &self.post, size));
        }
        let Some(drawn) = &self.drawn else {
            return FrameCounters::default();
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("rooms pass"),
            color_attachments: &[Some(drawn.color(CLEAR))],
            depth_stencil_attachment: Some(drawn.depth()),
            ..Default::default()
        });
        let eye = [camera.eye[0], camera.eye[1], camera.eye[2]];
        let draws = shadows + rooms.draw(&mut pass, eye, params.filter);
        drop(pass);
        let settings = rooms.settings();
        let post = self.post.finish(
            (&gpu.queue, encoder),
            (drawn, color),
            (settings, Some(&camera)),
        );
        FrameCounters {
            draw_calls: draws + post.draw_calls,
            bytes_uploaded: sent + post.bytes_uploaded,
        }
    }

    /// Draw into a window's frame and present it; with `capture`, also
    /// return the presented pixels.
    pub fn present(
        &mut self,
        gpu: &Gpu,
        scene: (Scene, SceneParams),
        (frame, depth): (wgpu::SurfaceTexture, &wgpu::TextureView),
        capture: bool,
    ) -> Result<(FrameCounters, Option<Rgba8>), Error> {
        let texture = &frame.texture;
        let size = Size::new(texture.width(), texture.height());
        // the pipelines' format: the texture's own, or its sRGB view
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.format),
            ..Default::default()
        });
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
    let mut renderer = Renderer::new(gpu, FORMAT);
    renderer.encode(gpu, (scene, params), (&view, &depth, size), &mut encoder);
    let readback = Readback::record(gpu, &texture, &mut encoder);
    gpu.queue.submit([encoder.finish()]);
    readback.finish(gpu)
}

fn begin<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    (samples, color): (&wgpu::TextureView, &wgpu::TextureView),
    depth: &wgpu::TextureView,
) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene pass"),
        color_attachments: &[Some(graphics_targets::color(samples, color, CLEAR))],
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
