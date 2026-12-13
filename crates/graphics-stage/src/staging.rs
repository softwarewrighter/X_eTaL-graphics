//! The stage of an open graphics with the GPU it is made on: making
//! and changing its skies and sprays (its lights: lighting.rs).

use graphics_effects::{Emitter, Sky, Spray};

use crate::Stage;

pub struct Staging<'a> {
    pub gpu: (&'a wgpu::Device, &'a wgpu::Queue, wgpu::TextureFormat),
    pub stage: &'a mut Stage,
}

pub(crate) fn text(e: impl ToString) -> String {
    e.to_string()
}

impl Staging<'_> {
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
