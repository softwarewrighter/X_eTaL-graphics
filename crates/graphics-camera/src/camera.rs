//! Projection, view and model matrices, and the uniforms a shader reads.

use bytemuck::{Pod, Zeroable};
use glam::camera::rh::{proj, view};
use glam::{Mat4, Vec3};

use crate::Surface;

/// Where the camera looks at the cube from.
const EYE: Vec3 = Vec3::new(0.0, 1.1, 2.6);
/// Vertical field of view in degrees.
const FOV_Y: f32 = 45.0;
const NEAR: f32 = 0.1;
const FAR: f32 = 100.0;

/// A right-handed perspective projection to wgpu's NDC: Y up, depth
/// 0..1 (the convention glam names after Direct3D).
pub fn perspective(fov_y_degrees: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    proj::directx::perspective(fov_y_degrees.to_radians(), aspect, near, far)
}

/// A right-handed view matrix from `eye` toward `target`.
pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
    view::look_at_mat4(eye, target, up)
}

/// The cube's rotation at `degrees`: about Y by the angle, tipped about
/// X by a quarter of it so every face comes into view.
pub fn cube_model(degrees: f32) -> Mat4 {
    let a = degrees.to_radians();
    Mat4::from_rotation_y(a) * Mat4::from_rotation_x(a / 4.0)
}

/// Projection x view x model for the cube at `degrees` and `aspect`.
pub fn mvp(degrees: f32, aspect: f32) -> Mat4 {
    let view = look_at(EYE, Vec3::ZERO, Vec3::Y);
    perspective(FOV_Y, aspect, NEAR, FAR) * view * cube_model(degrees)
}

/// What the lit-mesh and sprite shaders read: the full transform, the
/// model rotation (for normals), the eye (w 1), fog (color, density in
/// w; 0 is none), and the camera's right and up (sprites face along
/// them).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct CameraUniforms {
    pub mvp: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4],
    pub eye: [f32; 4],
    pub fog: [f32; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
    /// Light the drawn thing gives off (r g b; w unused), added after
    /// the lighting and before the fog.
    pub glow: [f32; 4],
    /// Its surface: metallic, roughness, alpha, and 1 for metal-roughness
    /// shading (0: diffuse, as plain surfaces are lit).
    pub surface: [f32; 4],
}

impl CameraUniforms {
    pub fn cube(degrees: f32, aspect: f32) -> Self {
        CameraUniforms {
            mvp: mvp(degrees, aspect).to_cols_array_2d(),
            model: cube_model(degrees).to_cols_array_2d(),
            eye: EYE.extend(1.0).to_array(),
            fog: [0.0; 4],
            right: [1.0, 0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0, 0.0],
            glow: [0.0; 4],
            surface: [0.0, 1.0, 1.0, 0.0],
        }
    }

    /// The same, with fog of `color` (linear) thickening by `density`
    /// a meter (light reaching the eye falls as exp(-density x distance)).
    pub fn with_fog(self, color: [f32; 3], density: f32) -> Self {
        CameraUniforms {
            fog: [color[0], color[1], color[2], density],
            ..self
        }
    }

    /// The same, for a thing of surface `s`: its glow and material.
    pub fn with_surface(self, s: &Surface) -> Self {
        let [r, g, b] = s.glow;
        CameraUniforms {
            glow: [r, g, b, 0.0],
            surface: [
                s.metallic,
                s.roughness,
                s.alpha,
                f32::from(u8::from(s.shaded)),
            ],
            ..self
        }
    }
}
