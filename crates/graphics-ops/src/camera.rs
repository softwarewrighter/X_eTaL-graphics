//! Cameras: how a frame's lit things are seen, as a spin about the
//! cube or a first-person eye, with fog toward the background.

use glam::Vec3;
use graphics_math::{CameraUniforms, FirstPerson};
use graphics_wgpu::CLEAR;

use crate::Graphics;

#[derive(Clone, Copy, Debug)]
pub(crate) enum View {
    /// The cube's view, turned this many degrees.
    Orbit(f32),
    FirstPerson(FirstPerson),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Camera {
    view: View,
    fog: f32,
}

impl Camera {
    /// The uniforms for a target of `aspect` (width over height).
    pub(crate) fn uniforms(&self, aspect: f32) -> CameraUniforms {
        let uniforms = match self.view {
            View::Orbit(angle) => CameraUniforms::cube(angle, aspect),
            View::FirstPerson(eye) => eye.uniforms(aspect),
        };
        let fog = [CLEAR.r, CLEAR.g, CLEAR.b].map(|c| c as f32);
        uniforms.with_fog(fog, self.fog)
    }
}

impl Graphics {
    /// A camera: the cube's view at 0 degrees, no fog.
    pub fn camera_create(&mut self) -> Result<i64, String> {
        let camera = Camera {
            view: View::Orbit(0.0),
            fog: 0.0,
        };
        self.cameras.insert(camera).map_err(|e| e.to_string())
    }

    /// The cube's view, turned `angle_deg` about the vertical.
    pub fn camera_orbit(&mut self, id: i64, angle_deg: f64) -> Result<(), String> {
        let camera = self.cameras.get_mut(id).map_err(|e| e.to_string())?;
        camera.view = View::Orbit(angle_deg as f32);
        Ok(())
    }

    /// A first-person eye: x, y, z (meters), yaw and pitch (degrees).
    pub fn camera_first_person(&mut self, id: i64, eye: &[f64]) -> Result<(), String> {
        let &[x, y, z, yaw, pitch] = eye else {
            return Err(format!(
                "camera_first_person: 5 Floats (x, y, z, yaw, pitch), got {}",
                eye.len()
            ));
        };
        let camera = self.cameras.get_mut(id).map_err(|e| e.to_string())?;
        let at = Vec3::new(x as f32, y as f32, z as f32);
        camera.view = View::FirstPerson(FirstPerson::new(at, yaw as f32, pitch as f32));
        Ok(())
    }

    /// Fog toward the background: `density` 0 is none; light falls to
    /// 1/e by 1/density meters.
    pub fn camera_fog(&mut self, id: i64, density: f64) -> Result<(), String> {
        if !(density >= 0.0 && density.is_finite()) {
            return Err(format!("fog density {density}: must be 0 or more"));
        }
        let camera = self.cameras.get_mut(id).map_err(|e| e.to_string())?;
        camera.fog = density as f32;
        Ok(())
    }
}
