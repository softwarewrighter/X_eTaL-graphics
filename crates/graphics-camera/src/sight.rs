//! What a first-person eye sees: its view and the uniforms the shaders
//! read, through a 70-degree lens.

use glam::{Mat4, Vec3};

use crate::FirstPerson;
use crate::camera::{CameraUniforms, perspective};

const FOV_Y: f32 = 70.0;
const NEAR: f32 = 0.05;
/// Far enough that the eye seeing the largest instancing field (100,000
/// cubes, about 660 m to its far corner) sees it whole.
const FAR: f32 = 1000.0;

impl FirstPerson {
    /// The view matrix (world to camera).
    pub fn view(&self) -> Mat4 {
        glam::camera::rh::view::look_to_mat4(self.position, self.forward(), Vec3::Y)
    }

    /// What the shaders read for world-space meshes and sprites (no fog).
    pub fn uniforms(&self, aspect: f32) -> CameraUniforms {
        let projection = perspective(FOV_Y, aspect, NEAR, FAR);
        CameraUniforms {
            mvp: (projection * self.view()).to_cols_array_2d(),
            model: Mat4::IDENTITY.to_cols_array_2d(),
            eye: self.position.extend(1.0).to_array(),
            fog: [0.0; 4],
            right: self.right().extend(0.0).to_array(),
            up: [0.0, 1.0, 0.0, 0.0],
            glow: [0.0; 4],
            surface: [0.0, 1.0, 1.0, 0.0],
        }
    }
}
