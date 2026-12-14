//! The lights, skies and sprays of an open graphics, the empty set of
//! lights a frame without any binds, and what finishes its frames.

use graphics_effects::{Sky, Spray};
use graphics_ids::{IdError, Kind, Registry};
use graphics_lights::Lights;
use graphics_post::Post;
use graphics_shadows::Shadows;

pub struct Stage {
    pub lights: Registry<Lights>,
    pub skies: Registry<Sky>,
    pub sprays: Registry<Spray>,
    /// No lights: bound when a frame lists none.
    pub none: Lights,
    /// What draws a frame's shadows into its lights' maps.
    pub shadows: Shadows,
    /// What finishes a frame (drawn in HDR) into its target.
    pub post: Post,
}

impl Stage {
    /// The stage for frames finished into targets of `format`.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Stage {
        Stage {
            lights: Registry::new(Kind::Lights),
            skies: Registry::new(Kind::Sky),
            sprays: Registry::new(Kind::Spray),
            none: Lights::new(device),
            shadows: Shadows::new(device),
            post: Post::new(device, format),
        }
    }

    /// Free `id` if it names a set of lights, a sky or a spray (None if
    /// it names something else).
    pub fn release(&mut self, id: i64) -> Option<Result<(), IdError>> {
        match Kind::of(id)? {
            Kind::Lights => Some(self.lights.release(id).map(drop)),
            Kind::Sky => Some(self.skies.release(id).map(drop)),
            Kind::Spray => Some(self.sprays.release(id).map(drop)),
            _ => None,
        }
    }
}
