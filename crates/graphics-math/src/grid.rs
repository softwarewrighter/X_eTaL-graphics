//! Grid levels: a 2-D array of cells, each open floor (code 0) or a
//! wall of a material (its texture layer, 1 to 4), CELL meters a side,
//! as the early first-person games built their maps, with a light level
//! a cell. X_eTaL will send the same arrays. Walls the camera cannot
//! walk into (the demo's game state, P9).

use glam::Vec3;

use crate::Material;

/// Meters a cell is wide and deep.
pub const CELL: f32 = 2.0;
/// Meters from floor to ceiling.
pub const WALL_HEIGHT: f32 = 2.5;

/// A grid level: `width` cells along x, `depth` along z, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub width: u32,
    pub depth: u32,
    cells: Vec<u8>,
    /// How lit each cell is, 0 to 1.
    light: Vec<f32>,
}

impl Grid {
    /// A grid, if it has width x depth cells, each 0 or a wall material.
    pub fn new(width: u32, depth: u32, cells: Vec<u8>) -> Result<Grid, String> {
        if width == 0 || depth == 0 {
            return Err(format!(
                "grid size {width}x{depth}: both must be at least 1"
            ));
        }
        let want = width as usize * depth as usize;
        if cells.len() != want {
            return Err(format!(
                "a {width}x{depth} grid needs {want} cells, got {}",
                cells.len()
            ));
        }
        if let Some(bad) = cells
            .iter()
            .find(|&&c| c != 0 && Material::from_code(c).is_none())
        {
            return Err(format!(
                "cell code {bad}: 0 is open, 1 to 4 a wall material"
            ));
        }
        let light = vec![1.0; cells.len()];
        Ok(Grid {
            width,
            depth,
            cells,
            light,
        })
    }

    /// The grid with a light level a cell (0 dark to 255 fully lit).
    pub fn with_light(self, light: Vec<u8>) -> Result<Grid, String> {
        if light.len() != self.cells.len() {
            return Err(format!(
                "light for a {}x{} grid needs {} cells, got {}",
                self.width,
                self.depth,
                self.cells.len(),
                light.len()
            ));
        }
        let light = light.into_iter().map(|l| f32::from(l) / 255.0).collect();
        Ok(Grid { light, ..self })
    }

    /// The cell's code at (x, z); outside the grid counts as wall.
    pub fn code(&self, x: i32, z: i32) -> u8 {
        self.index(x, z)
            .map_or(Material::Brick as u8, |i| self.cells[i])
    }

    /// How lit the cell at (x, z) is, 0 to 1 (outside: fully).
    pub fn light(&self, x: i32, z: i32) -> f32 {
        self.index(x, z).map_or(1.0, |i| self.light[i])
    }

    fn index(&self, x: i32, z: i32) -> Option<usize> {
        let inside = (0..self.width as i32).contains(&x) && (0..self.depth as i32).contains(&z);
        inside.then(|| (z as u32 * self.width + x as u32) as usize)
    }

    pub fn is_wall(&self, x: i32, z: i32) -> bool {
        self.code(x, z) != 0
    }

    /// Where a body of `radius` at `from` ends up moving by `delta`:
    /// x then z, each stopping at a wall (so it slides along walls);
    /// height is not limited.
    pub fn slide(&self, from: Vec3, delta: Vec3, radius: f32) -> Vec3 {
        let mut p = from;
        for axis in [0, 2] {
            let (d, mut to) = (delta[axis], p);
            to[axis] += d;
            if d != 0.0 && self.blocked(to, radius) {
                to[axis] = match d > 0.0 {
                    true => ((p[axis] + radius) / CELL).ceil() * CELL - radius,
                    false => ((p[axis] - radius) / CELL).floor() * CELL + radius,
                };
            }
            p = to;
        }
        Vec3::new(p.x, from.y + delta.y, p.z)
    }

    /// Whether a square of half-size `r` around `p` overlaps a wall.
    fn blocked(&self, p: Vec3, r: f32) -> bool {
        let span = |a: f32| ((a - r) / CELL).floor() as i32..((a + r) / CELL).ceil() as i32;
        span(p.z).any(|z| span(p.x).any(|x| self.is_wall(x, z)))
    }
}
