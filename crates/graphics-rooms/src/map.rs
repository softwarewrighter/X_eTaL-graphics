//! The rooms map: a character a cell. `#` and `B` walls of stone and
//! brick; `.` floor under the roof, `_` floor open to the sky, `~` the
//! pool (open to the sky); `o` a pillar, `t` a brazier, `f` the
//! fountain in the pool; `^ > v <` the start facing north, east, south
//! or west.

/// A cell's side and a wall's height, in meters (graphics-math's).
pub const CELL: f32 = 2.0;
pub const WALL_HEIGHT: f32 = 2.5;
/// How high the eye is above the floor.
const EYE: f32 = 1.6;

#[derive(Clone, Debug, PartialEq)]
pub struct RoomMap {
    pub width: usize,
    pub depth: usize,
    cells: Vec<char>,
    /// Where the eye starts, and its yaw.
    pub start: ([f32; 3], f32),
    /// Where the braziers and the fountain stand, on the floor.
    pub torches: Vec<[f32; 3]>,
    pub fountains: Vec<[f32; 3]>,
}

impl RoomMap {
    pub fn parse(text: &str) -> Result<RoomMap, String> {
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let width = lines.first().map_or(0, |l| l.chars().count());
        let mut map = RoomMap {
            width,
            depth: lines.len(),
            cells: Vec::new(),
            start: ([0.0; 3], 0.0),
            torches: Vec::new(),
            fountains: Vec::new(),
        };
        let mut started = false;
        for (z, line) in lines.iter().enumerate() {
            let n = line.chars().count();
            if n != width {
                return Err(format!("line {}: {n} cells, line 1 has {width}", z + 1));
            }
            for (x, c) in line.chars().enumerate() {
                if !"#B._~fot^>v<".contains(c) {
                    return Err(format!(
                        "line {}, column {}: unknown cell '{c}'",
                        z + 1,
                        x + 1
                    ));
                }
                let floor = map.center(x, z);
                match c {
                    't' => map.torches.push(floor),
                    'f' => map.fountains.push(floor),
                    _ => {}
                }
                if let Some(yaw) = "^>v<".find(c) {
                    map.start = ([floor[0], EYE, floor[2]], 90.0 * yaw as f32);
                    started = true;
                }
                map.cells.push(c);
            }
        }
        if !started {
            return Err("no start (one of ^ > v <)".to_string());
        }
        Ok(map)
    }

    /// The middle of cell (`x`, `z`) on the floor, in meters.
    pub fn center(&self, x: usize, z: usize) -> [f32; 3] {
        [(x as f32 + 0.5) * CELL, 0.0, (z as f32 + 0.5) * CELL]
    }

    /// The cell at (`x`, `z`); a wall beyond the map.
    pub fn at(&self, x: i64, z: i64) -> char {
        let inside = (0..self.width as i64).contains(&x) && (0..self.depth as i64).contains(&z);
        match inside {
            true => self.cells[z as usize * self.width + x as usize],
            false => '#',
        }
    }

    /// The map as graphics-math's level text, to walk in: walls, and
    /// the pillars, braziers and fountain in the way, as `#`; the
    /// floors and the pool open.
    pub fn level_text(&self) -> String {
        let mut text = String::new();
        for (k, c) in self.cells.iter().enumerate() {
            text.push(match c {
                '#' | 'B' | 'o' | 't' | 'f' => '#',
                '.' | '_' | '~' => '.',
                start => *start,
            });
            if (k + 1) % self.width == 0 {
                text.push('\n');
            }
        }
        text
    }
}
