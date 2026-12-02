//! Levels from map text: the grid, where the player starts, how lit
//! each cell is, and the sprites standing in it. A line a row, a
//! character a cell:
//!
//! - `.` open, `,` open and dark
//! - `#` brick, `S` stone, `P` planks, `T` tiles (walls)
//! - `^ > v <` the start (open), facing north, east, south or west
//! - `l` a lamp, `b` a barrel, `p` a plant (open, a sprite standing in it)

use glam::Vec3;

use crate::grid::{CELL, Grid};
use crate::{FirstPerson, Material};

/// How lit a dark cell (`,`) is.
pub const DARK: f32 = 0.35;
const EYE_HEIGHT: f32 = 1.6;

/// What a sprite shows: a layer of the sprite art, in this order.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteKind {
    Lamp = 0,
    Barrel = 1,
    Plant = 2,
}

/// A sprite standing at `position` (the middle of its base).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite {
    pub position: Vec3,
    pub kind: SpriteKind,
}

/// A level read from a map.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub grid: Grid,
    pub start: FirstPerson,
    pub sprites: Vec<Sprite>,
}

/// What one map character means: a cell code, a light level, and
/// maybe a start yaw or a sprite.
struct Cell {
    code: u8,
    light: u8,
    start: Option<f32>,
    sprite: Option<SpriteKind>,
}

impl Level {
    /// The level a map describes; errors name the line and column.
    pub fn parse(text: &str) -> Result<Level, String> {
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let width = lines.first().map_or(0, |l| l.chars().count());
        let (mut codes, mut light, mut sprites, mut start) = (vec![], vec![], vec![], None);
        for (z, line) in lines.iter().enumerate() {
            let n = line.chars().count();
            if n != width {
                return Err(format!("line {}: {n} cells, line 1 has {width}", z + 1));
            }
            for (x, c) in line.chars().enumerate() {
                let at = |what: String| format!("line {}, column {}: {what}", z + 1, x + 1);
                let cell = cell(c).ok_or_else(|| at(format!("unknown cell '{c}'")))?;
                let floor = Vec3::new((x as f32 + 0.5) * CELL, 0.0, (z as f32 + 0.5) * CELL);
                if let Some(yaw) = cell.start {
                    if start.is_some() {
                        return Err(at("a second start".into()));
                    }
                    let eye = floor + Vec3::Y * EYE_HEIGHT;
                    start = Some(FirstPerson::new(eye, yaw, 0.0));
                }
                if let Some(kind) = cell.sprite {
                    sprites.push(Sprite {
                        position: floor,
                        kind,
                    });
                }
                codes.push(cell.code);
                light.push(cell.light);
            }
        }
        let start = start.ok_or("no start (one of ^ > v <)")?;
        let grid = Grid::new(width as u32, lines.len() as u32, codes)?.with_light(light)?;
        Ok(Level {
            grid,
            start,
            sprites,
        })
    }
}

fn cell(c: char) -> Option<Cell> {
    let open = |light: u8, start, sprite| Cell {
        code: 0,
        light,
        start,
        sprite,
    };
    let wall = |m: Material| Cell {
        code: m as u8,
        light: 255,
        start: None,
        sprite: None,
    };
    Some(match c {
        '.' => open(255, None, None),
        ',' => open((DARK * 255.0).round() as u8, None, None),
        '^' => open(255, Some(0.0), None),
        '>' => open(255, Some(90.0), None),
        'v' => open(255, Some(180.0), None),
        '<' => open(255, Some(270.0), None),
        'l' => open(255, None, Some(SpriteKind::Lamp)),
        'b' => open(255, None, Some(SpriteKind::Barrel)),
        'p' => open(255, None, Some(SpriteKind::Plant)),
        '#' => wall(Material::Brick),
        'S' => wall(Material::Stone),
        'P' => wall(Material::Planks),
        'T' => wall(Material::Tiles),
        _ => return None,
    })
}
