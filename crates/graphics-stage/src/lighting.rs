//! Making and changing an open graphics' sets of lights: their lights,
//! the sun's strength, what casts shadows, and the light from all
//! around (a white light's strength, or a sky's light).

use graphics_clusters::PointLight;
use graphics_environment::Environment;
use graphics_lights::{Lights, MOST_CASTERS};

use crate::Staging;
use crate::staging::text;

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

    /// Whether the sun casts shadows in frames `id` lights, and how many
    /// of its lights do (the first ones), from 2 Floats: the id.
    pub fn shadows(&mut self, id: i64, row: &[f64]) -> Result<i64, String> {
        let [sun, casters] = row[..] else {
            return Err(format!(
                "shadows: {} Floats, where it takes 2 (the sun: 0 or 1; how many lights cast: 0 to {MOST_CASTERS})",
                row.len()
            ));
        };
        if sun != 0.0 && sun != 1.0 {
            return Err(format!(
                "shadows: the sun {sun}: it must be 0 (no shadows) or 1"
            ));
        }
        if casters.fract() != 0.0 || !(0.0..=MOST_CASTERS as f64).contains(&casters) {
            return Err(format!(
                "shadows: {casters} lights: it must be a whole number from 0 to {MOST_CASTERS}"
            ));
        }
        let (device, _, _) = self.gpu;
        let lights = self.stage.lights.get_mut(id).map_err(text)?;
        lights.shadows(device, sun == 1.0, casters as usize);
        Ok(id)
    }

    /// How strong the light from all around is with `id`'s lights (a
    /// white light's, or with a sky lighting them, how much of its
    /// light; 0.15 unless set): the id.
    pub fn ambient(&mut self, id: i64, strength: f64) -> Result<i64, String> {
        if strength.is_nan() || strength < 0.0 {
            return Err(format!("ambient: {strength}: it must not be negative"));
        }
        self.stage.lights.get_mut(id).map_err(text)?.ambient = strength as f32;
        Ok(id)
    }

    /// Light the things `id` lights from sky `sky` all around them
    /// (diffuse and reflected: image-based lighting), or with 0 from a
    /// white light again: the id.
    pub fn skylight(&mut self, id: i64, sky: i64) -> Result<i64, String> {
        let environment = match sky {
            0 => None,
            sky => Some(Environment::of_sky(
                &self.stage.skies.get(sky).map_err(text)?.colors,
            )),
        };
        let (device, queue, _) = self.gpu;
        let lights = self.stage.lights.get_mut(id).map_err(text)?;
        lights.environment((device, queue), environment.as_ref());
        Ok(id)
    }
}
