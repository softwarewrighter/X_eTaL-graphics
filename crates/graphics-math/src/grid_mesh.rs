//! A grid level as one mesh: a floor and a ceiling for each open
//! cell, and only the wall faces that face an open cell (none hidden,
//! none toward the outside).

use glam::Vec3;

use crate::Material;
use crate::blocks::{TEXELS_PER_METER, TEXTURE_SIDE};
use crate::grid::{CELL, Grid, WALL_HEIGHT};
use crate::mesh::{Uv, Vertex, push_face};

const FLOOR: [f32; 3] = [0.85, 0.85, 0.85];
const CEILING: [f32; 3] = [0.45, 0.45, 0.48];
const WALL: [f32; 3] = [1.0, 1.0, 1.0];

/// The mesh, or an error if it would need more vertices than 16-bit
/// indices reach.
pub fn grid_mesh(grid: &Grid) -> Result<(Vec<Vertex>, Vec<u16>), String> {
    let mut mesh = (Vec::new(), Vec::new());
    let uv = Uv::World(TEXELS_PER_METER / TEXTURE_SIDE);
    let flat = Vec3::new(CELL / 2.0, 0.0, CELL / 2.0);
    let block = Vec3::new(CELL / 2.0, WALL_HEIGHT / 2.0, CELL / 2.0);
    for z in 0..grid.depth as i32 {
        for x in 0..grid.width as i32 {
            let at = |y: f32| Vec3::new((x as f32 + 0.5) * CELL, y, (z as f32 + 0.5) * CELL);
            if mesh.0.len() + 6 * 4 > usize::from(u16::MAX) {
                return Err(format!(
                    "a {}x{} grid needs more vertices than 16-bit indices reach",
                    grid.width, grid.depth
                ));
            }
            let code = grid.code(x, z);
            let lit = |c: [f32; 3], light: f32| c.map(|v| v * light);
            if code == 0 {
                let light = grid.light(x, z);
                let floor = (lit(FLOOR, light), Material::Tiles as u32, uv);
                push_face(&mut mesh, (at(0.0), flat), Vec3::Y, floor);
                let ceiling = (lit(CEILING, light), Material::Stone as u32, uv);
                push_face(&mut mesh, (at(WALL_HEIGHT), flat), Vec3::NEG_Y, ceiling);
                continue;
            }
            for (dx, dz, normal) in [
                (1, 0, Vec3::X),
                (-1, 0, Vec3::NEG_X),
                (0, 1, Vec3::Z),
                (0, -1, Vec3::NEG_Z),
            ] {
                let inside = (0..grid.width as i32).contains(&(x + dx))
                    && (0..grid.depth as i32).contains(&(z + dz));
                if inside && !grid.is_wall(x + dx, z + dz) {
                    let light = grid.light(x + dx, z + dz);
                    let surface = (lit(WALL, light), u32::from(code), uv);
                    push_face(&mut mesh, (at(WALL_HEIGHT / 2.0), block), normal, surface);
                }
            }
        }
    }
    Ok(mesh)
}
