//! The stage of an open graphics with the GPU it is made on: making
//! and changing its lights, skies and sprays.

use graphics_clusters::PointLight;
use graphics_effects::{Emitter, Sky, Spray};
use graphics_lights::Lights;

use crate::Stage;

pub struct Staging<'a> {
    pub gpu: (&'a wgpu::Device, &'a wgpu::Queue, wgpu::TextureFormat),
    pub stage: &'a mut Stage,
}

fn text(e: impl ToString) -> String {
    e.to_string()
}

impl Staging<'_> {
    /// A set of point lights from rows of 7 Floats (x y z radius r g b):
    /// its id.
    pub fn lights(&mut self, rows: &[f64]) -> Result<i64, String> {
        let (device, queue, _) = self.gpu;
        let list = PointLight::from_rows(rows)?;
        let mut lights = Lights::new(device);
        lights.set(device, queue, list);
        self.stage.lights.insert(lights).map_err(text)
    }

    /// Set `id`'s lights to `rows` from now on (as many as they are): the id.
    pub fn lights_set(&mut self, id: i64, rows: &[f64]) -> Result<i64, String> {
        let (device, queue, _) = self.gpu;
        let list = PointLight::from_rows(rows)?;
        self.stage
            .lights
            .get_mut(id)
            .map_err(text)?
            .set(device, queue, list);
        Ok(id)
    }

    /// How strong the sun is with `id`'s lights (1 full, 0 out): the id.
    pub fn sun(&mut self, id: i64, strength: f64) -> Result<i64, String> {
        if !(0.0..=1.0).contains(&strength) {
            return Err(format!("sun: {strength}: it must be a number from 0 to 1"));
        }
        self.stage.lights.get_mut(id).map_err(text)?.sun = strength as f32;
        Ok(id)
    }

    /// A sky from 9 Floats (zenith, horizon, ground: r g b each): its id.
    pub fn sky(&mut self, row: &[f64]) -> Result<i64, String> {
        let (device, _, format) = self.gpu;
        let sky = Sky::new((device, format), Sky::colors(row)?);
        self.stage.skies.insert(sky).map_err(text)
    }

    /// A spray from 13 Floats (x y z rate life speed spread gravity size
    /// r g b alpha), at time 0: its id.
    pub fn spray(&mut self, row: &[f64]) -> Result<i64, String> {
        let (device, _, format) = self.gpu;
        let spray = Spray::new((device, format), Emitter::from_row(row)?);
        self.stage.sprays.insert(spray).map_err(text)
    }

    /// Spray `id` as it is `seconds` after it started: the id.
    pub fn spray_at(&mut self, id: i64, seconds: f64) -> Result<i64, String> {
        if !seconds.is_finite() {
            return Err(format!(
                "spray: time {seconds}: it must be a number of seconds"
            ));
        }
        self.stage.sprays.get_mut(id).map_err(text)?.time = seconds;
        Ok(id)
    }
}
