//! Grid levels: a 2-D array of cells, each open floor (code 0) or a
//! wall of a material (its texture layer, 1 to 4), CELL meters a side,
//! as the early first-person games built their maps. X_eTaL will send
//! the same array. Read from a map text, and walls the camera cannot
//! walk into (the demo's game state, P9).

use glam::Vec3;

use crate::{FirstPerson, Material};

/// Meters a cell is wide and deep.
pub const CELL: f32 = 2.0;
/// Meters from floor to ceiling.
pub const WALL_HEIGHT: f32 = 2.5;
const EYE_HEIGHT: f32 = 1.6;

/// A grid level: `width` cells along x, `depth` along z, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub width: u32,
    pub depth: u32,
    cells: Vec<u8>,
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
        Ok(Grid {
            width,
            depth,
            cells,
        })
    }

    /// A grid and its start from a map: a line a row, a character a
    /// cell: `.` open, `#` brick, `S` stone, `P` planks, `T` tiles, and
    /// one start facing north `^`, east `>`, south `v` or west `<`.
    pub fn parse(text: &str) -> Result<(Grid, FirstPerson), String> {
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let width = lines.first().map_or(0, |l| l.chars().count());
        let (mut cells, mut start) = (Vec::new(), None);
        for (z, line) in lines.iter().enumerate() {
            let n = line.chars().count();
            if n != width {
                return Err(format!("line {}: {n} cells, line 1 has {width}", z + 1));
            }
            for (x, c) in line.chars().enumerate() {
                let at = |what: &str| format!("line {}, column {}: {what}", z + 1, x + 1);
                let code = match c {
                    '.' => 0,
                    '#' => Material::Brick as u8,
                    'S' => Material::Stone as u8,
                    'P' => Material::Planks as u8,
                    'T' => Material::Tiles as u8,
                    '^' | '>' | 'v' | '<' if start.is_some() => return Err(at("a second start")),
                    '^' | '>' | 'v' | '<' => {
                        let yaw = match c {
                            '^' => 0.0,
                            '>' => 90.0,
                            'v' => 180.0,
                            _ => 270.0,
                        };
                        let p =
                            Vec3::new((x as f32 + 0.5) * CELL, EYE_HEIGHT, (z as f32 + 0.5) * CELL);
                        start = Some(FirstPerson::new(p, yaw, 0.0));
                        0
                    }
                    _ => return Err(at(&format!("unknown cell '{c}'"))),
                };
                cells.push(code);
            }
        }
        let start = start.ok_or("no start (one of ^ > v <)")?;
        Ok((Grid::new(width as u32, lines.len() as u32, cells)?, start))
    }

    /// The cell's code at (x, z); outside the grid counts as wall.
    pub fn code(&self, x: i32, z: i32) -> u8 {
        let inside = (0..self.width as i32).contains(&x) && (0..self.depth as i32).contains(&z);
        match inside {
            true => self.cells[(z as u32 * self.width + x as u32) as usize],
            false => Material::Brick as u8,
        }
    }

    pub fn is_wall(&self, x: i32, z: i32) -> bool {
        self.code(x, z) != 0
    }

    /// Where a body of `radius` at `from` ends up moving by `delta`:
    /// x then z, each stopping at a wall (so it slides along walls);
    /// height is not limited.
    pub fn slide(&self, from: Vec3, delta: Vec3, radius: f32) -> Vec3 {
        let moved = self.step(from, 0, delta.x, radius);
        let moved = self.step(moved, 2, delta.z, radius);
        Vec3::new(moved.x, from.y + delta.y, moved.z)
    }

    /// Move along one axis (0 x, 2 z) by `d`, or up to the wall.
    fn step(&self, p: Vec3, axis: usize, d: f32, r: f32) -> Vec3 {
        let mut to = p;
        to[axis] += d;
        if d == 0.0 || !self.blocked(to, r) {
            return to;
        }
        to[axis] = match d > 0.0 {
            true => ((p[axis] + r) / CELL).ceil() * CELL - r,
            false => ((p[axis] - r) / CELL).floor() * CELL + r,
        };
        to
    }

    /// Whether a square of half-size `r` around `p` overlaps a wall.
    fn blocked(&self, p: Vec3, r: f32) -> bool {
        let span = |a: f32| ((a - r) / CELL).floor() as i32..((a + r) / CELL).ceil() as i32;
        span(p.z).any(|z| span(p.x).any(|x| self.is_wall(x, z)))
    }
}
