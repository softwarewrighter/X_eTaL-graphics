//! A camera as the operations keep one: how a frame's lit things are
//! seen, as a spin about the cube or a first-person eye, with fog.

use crate::{CameraUniforms, FirstPerson};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View {
    /// The cube's view, turned this many degrees.
    Orbit(f32),
    FirstPerson(FirstPerson),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub view: View,
    /// Fog density (0 none; light falls to 1/e by 1/density meters).
    pub fog: f32,
}

impl Camera {
    /// The uniforms for a target of `aspect` (width over height), fog
    /// fading toward `background` (linear r g b).
    pub fn uniforms(&self, aspect: f32, background: [f32; 3]) -> CameraUniforms {
        let uniforms = match self.view {
            View::Orbit(angle) => CameraUniforms::cube(angle, aspect),
            View::FirstPerson(eye) => eye.uniforms(aspect),
        };
        uniforms.with_fog(background, self.fog)
    }
}
