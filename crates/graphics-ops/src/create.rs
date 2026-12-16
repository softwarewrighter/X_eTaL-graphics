//! Making resources from X_eTaL's arrays: targets, flat and lit
//! meshes, grid levels, sprites. Each returns the new resource's id.

use graphics_math::{Grid, grid_mesh};
use graphics_post::HDR;
use graphics_scenes::{LitMesh, Sprites, Triangle};

use crate::graphics::{Mesh, text};
use crate::render::Target;
use crate::{Graphics, arrays};

impl Graphics {
    /// An offscreen target of `width` x `height` pixels.
    pub fn target_create(&mut self, width: i64, height: i64) -> Result<i64, String> {
        let target = Target::new((&self.gpu, &self.stage.post), (width, height))?;
        self.targets.insert(target).map_err(text)
    }

    /// Flat triangles in clip space: x, y, r, g, b a vertex.
    pub fn flat_create(&mut self, xyrgb: &[f64]) -> Result<i64, String> {
        let vertices = arrays::flat_vertices(xyrgb)?;
        let flat = Triangle::flat(&self.gpu.device, HDR, &vertices);
        self.meshes.insert(Mesh::Flat(flat)).map_err(text)
    }

    /// A lit mesh: 12 Floats a vertex (arrays::MESH_FLOATS) and
    /// triangle indices into them.
    pub fn mesh_create(&mut self, vertices: &[f64], indices: &[i64]) -> Result<i64, String> {
        let vertices = arrays::vertices(vertices)?;
        let indices = arrays::indices(indices, vertices.len())?;
        let device = (&self.gpu.device, HDR);
        let mesh = LitMesh::new(device, "mesh", (vertices, indices), (&self.materials, None));
        self.meshes.insert(Mesh::Lit(mesh)).map_err(text)
    }

    /// A grid level: `width` x `depth` cell codes (0 open, 1 to 4 a
    /// wall material) and each cell's light, 0 to 1, row by row.
    pub fn grid_create(
        &mut self,
        width: i64,
        depth: i64,
        codes: &[i64],
        light: &[f64],
    ) -> Result<i64, String> {
        let (Ok(w), Ok(d)) = (u32::try_from(width), u32::try_from(depth)) else {
            return Err(format!(
                "grid size {width}x{depth}: both must be at least 1"
            ));
        };
        let grid = Grid::new(w, d, arrays::cells(codes)?)?.with_light(arrays::light(light)?)?;
        let mesh = grid_mesh(&grid)?;
        let device = (&self.gpu.device, HDR);
        let lit = LitMesh::new(device, "grid", mesh, (&self.materials, None));
        self.grids.insert((grid, lit)).map_err(text)
    }

    /// Sprites from x, z, kind triples (0 lamp, 1 barrel, 2 plant).
    pub fn sprites_create(&mut self, xzk: &[f64]) -> Result<i64, String> {
        let sprites = self.sprites_from(xzk)?;
        self.sprites.insert(sprites).map_err(text)
    }

    /// Move the sprites `id` names to these, keeping the id; written
    /// in place (the pipeline and art are kept).
    pub fn sprites_set(&mut self, id: i64, xzk: &[f64]) -> Result<(), String> {
        self.sprites.get(id).map_err(text)?;
        let sprites = arrays::sprites(xzk)?;
        let gpu = (&self.gpu.device, &self.gpu.queue);
        self.sprites.get_mut(id).map_err(text)?.set(gpu, &sprites);
        Ok(())
    }

    fn sprites_from(&self, xzk: &[f64]) -> Result<Sprites, String> {
        let sprites = arrays::sprites(xzk)?;
        let gpu = (&self.gpu.device, &self.gpu.queue, HDR);
        Ok(Sprites::new(gpu, &sprites))
    }
}
