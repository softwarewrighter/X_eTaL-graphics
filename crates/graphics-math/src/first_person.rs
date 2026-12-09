//! A first-person camera: a position, a yaw (turning left and right)
//! and a pitch (looking up and down). Yaw 0 looks down -Z and turns
//! right toward +X; walking stays on the ground plane.

use glam::{Mat4, Vec3};

use crate::camera::{CameraUniforms, perspective};

/// How far the camera may look up or down: short of straight up, where
/// the view would have no defined "right".
pub const PITCH_LIMIT_DEG: f32 = 89.0;
/// Where the walk scene starts: eye height, south of the center,
/// looking north (-Z).
const START: Vec3 = Vec3::new(0.0, 1.6, 7.0);
const FOV_Y: f32 = 70.0;
const NEAR: f32 = 0.05;
/// Far enough that the eye seeing the largest instancing field (100,000
/// cubes, about 660 m to its far corner) sees it whole.
const FAR: f32 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FirstPerson {
    pub position: Vec3,
    /// Degrees, kept in 0..360.
    pub yaw_deg: f32,
    /// Degrees, kept within +-PITCH_LIMIT_DEG.
    pub pitch_deg: f32,
}

/// Which way to walk: each of forward, right and up from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Walk {
    pub forward: f32,
    pub right: f32,
    pub up: f32,
}

impl Default for FirstPerson {
    fn default() -> Self {
        FirstPerson::new(START, 0.0, 0.0)
    }
}

impl FirstPerson {
    pub fn new(position: Vec3, yaw_deg: f32, pitch_deg: f32) -> Self {
        FirstPerson {
            position,
            yaw_deg: yaw_deg.rem_euclid(360.0),
            pitch_deg: pitch_deg.clamp(-PITCH_LIMIT_DEG, PITCH_LIMIT_DEG),
        }
    }

    /// The direction the camera looks, a unit vector.
    pub fn forward(&self) -> Vec3 {
        let (yaw, pitch) = (self.yaw_deg.to_radians(), self.pitch_deg.to_radians());
        Vec3::new(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            -yaw.cos() * pitch.cos(),
        )
    }

    /// The camera's right on the ground plane, a unit vector.
    pub fn right(&self) -> Vec3 {
        let yaw = self.yaw_deg.to_radians();
        Vec3::new(yaw.cos(), 0.0, yaw.sin())
    }

    /// Turn by `yaw_deg` (right is positive) and look up by `pitch_deg`.
    pub fn look(&mut self, yaw_deg: f32, pitch_deg: f32) {
        *self = FirstPerson::new(
            self.position,
            self.yaw_deg + yaw_deg,
            self.pitch_deg + pitch_deg,
        );
    }

    /// Walk `distance` the way `walk` says: forward and right along the
    /// ground (pitch ignored), up vertically; diagonals no faster.
    pub fn walk(&mut self, walk: Walk, distance: f32) {
        let ahead = Vec3::Y.cross(self.right());
        let flat = (ahead * walk.forward + self.right() * walk.right).clamp_length_max(1.0);
        self.position += (flat + Vec3::Y * walk.up.clamp(-1.0, 1.0)) * distance;
    }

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
        }
    }
}
