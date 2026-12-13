//! The rooms scene: built once, its lights and sprays moved to a time
//! each frame, drawn through graphics-draw in its order.

use graphics_draw::{Item, cast, ordered, update_all};
use graphics_effects::{Emitter, Sky, Spray};
use graphics_instanced::Rig;
use graphics_lights::Lights;
use graphics_math::CameraUniforms;
use graphics_metrics::FrameCounters;
use graphics_rooms::{RoomMap, lights, sprays};
use graphics_scenes::{Filter, Materials};
use graphics_shadows::Shadows;

const MAP: &str = include_str!("../../../levels/rooms.map");
const GLB: &[u8] = include_bytes!("../../../levels/rooms.glb");
/// The sky's zenith, horizon and ground (linear r g b), as
/// demos/05-rooms.xtl gives them.
pub const SKY: [[f32; 3]; 3] = [[0.12, 0.25, 0.6], [0.6, 0.7, 0.82], [0.3, 0.27, 0.24]];
/// How strong the sun is without shadows: dim, as the rooms are mostly
/// roofed and the roofs would not keep it out; with them, all of it.
pub const SUN: f32 = 0.15;

pub struct RoomScene {
    map: RoomMap,
    rig: Rig,
    lights: Lights,
    sky: Sky,
    sprays: Vec<Spray>,
    shadows: Shadows,
}

impl RoomScene {
    pub fn new(
        (device, queue, format): (&wgpu::Device, &wgpu::Queue, wgpu::TextureFormat),
        materials: &Materials,
    ) -> Result<RoomScene, String> {
        let map = RoomMap::parse(MAP)?;
        let model = graphics_gltf::parse(GLB)?;
        let rig = graphics_rigs::rig_from((device, queue, format), model, materials)?;
        let sprays = sprays(&map)
            .iter()
            .map(|row| Emitter::from_row(row).map(|e| Spray::new((device, format), e)))
            .collect::<Result<Vec<Spray>, String>>()?;
        let lights = Lights::new(device);
        Ok(RoomScene {
            shadows: Shadows::new(device),
            map,
            rig,
            lights,
            sky: Sky::new((device, format), SKY),
            sprays,
        })
    }

    /// Move it to `time` seconds with `count` moving lights, the sun
    /// and the braziers' lights casting `shadows` or not, and send what
    /// `camera` sees (before the passes): the bytes sent.
    pub fn update(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        (count, time, shadows): (usize, f64, bool),
        camera: &CameraUniforms,
    ) -> u64 {
        if shadows != self.lights.maps.sun {
            let casters = if shadows { self.map.torches.len() } else { 0 };
            self.lights.shadows(device, shadows, casters);
        }
        self.lights.sun = if shadows { 1.0 } else { SUN };
        self.lights
            .set(device, queue, lights(&self.map, count, time));
        let mut sent = self.lights.update(device, queue, camera).bytes_uploaded;
        for spray in &mut self.sprays {
            spray.time = time;
        }
        // every item has a camera here, so none is refused
        sent += update_all(&self.items(), queue, Some(camera)).unwrap_or(0);
        sent
    }

    /// Draw its shadows (after `update`, before its pass): the draws.
    pub fn cast(&self, encoder: &mut wgpu::CommandEncoder) -> FrameCounters {
        cast(&self.shadows, encoder, &self.lights, &self.items())
    }

    /// Draw it into an open pass seen from `eye`: the draw calls.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, eye: [f32; 3], filter: Filter) -> u32 {
        self.lights.bind(pass);
        let items = self.items();
        ordered(&items, eye)
            .iter()
            .map(|item| item.draw(pass, filter).draw_calls)
            .sum()
    }

    /// What it draws: the sky, the rooms' sets, the sprays.
    fn items(&self) -> Vec<Item<'_>> {
        let mut items = vec![Item::Sky(&self.sky)];
        items.extend(Item::tree(&self.rig));
        items.extend(self.sprays.iter().map(Item::Spray));
        items
    }
}
