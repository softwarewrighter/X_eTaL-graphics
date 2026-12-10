//! How a frame's lit things look: cameras (a spin about the cube or a
//! first-person eye, with fog toward the background), and the surface
//! of each lit thing (the light it gives off, its material).

use glam::Vec3;
use graphics_ids::Kind;
use graphics_math::{Camera, FirstPerson, Surface, View};

use crate::graphics::{Mesh, text};
use crate::{Graphics, arrays};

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

    /// Light `id` (a lit mesh, a grid or a set of instances) gives off
    /// from now on: red green blue, added after the lighting and before
    /// the fog (a set's times each row's color); 0 0 0 is none.
    pub fn glow_set(&mut self, id: i64, rgb: &[f64]) -> Result<(), String> {
        let glow = arrays::glow(rgb)?;
        self.surface_mut(id, "glow")?.glow = glow;
        Ok(())
    }

    /// The material of `id` (a lit mesh, a grid or a set of instances)
    /// from now on, as glTF's metal-roughness: metallic, roughness and
    /// optionally alpha, each 0 to 1. It is then shaded by metal and
    /// roughness; below alpha 1 it is drawn blended, after the opaque
    /// things, the farthest first.
    pub fn material_set(&mut self, id: i64, values: &[f64]) -> Result<(), String> {
        self.surface_mut(id, "have a material")?
            .set_material(values)
    }

    /// The surface of the lit thing `id`; `does` says what only a lit
    /// thing does, for the message when it is not one.
    fn surface_mut(&mut self, id: i64, does: &str) -> Result<&mut Surface, String> {
        match Kind::of(id) {
            Some(Kind::Mesh) => match self.meshes.get_mut(id).map_err(text)? {
                Mesh::Lit(lit) => Ok(&mut lit.surface),
                Mesh::Flat(_) => Err(format!("mesh {id} is flat: only lit meshes {does}")),
            },
            Some(Kind::Grid) => Ok(&mut self.grids.get_mut(id).map_err(text)?.1.surface),
            Some(Kind::Instances) => Ok(&mut self.instances.get_mut(id).map_err(text)?.surface),
            _ => Err(format!(
                "id {id} is not a lit mesh, a grid or a set of instances"
            )),
        }
    }
}
