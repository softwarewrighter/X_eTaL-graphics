//! Procedural textures, original patterns made in code (no third-party
//! art): plain white, brick, stone, planks and floor tiles. Each tiles
//! seamlessly and is the same on every run.

use crate::{Rgba8, Size};

/// A texture pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// White: a surface shows its color alone.
    Plain,
    Brick,
    Stone,
    Planks,
    Tiles,
}

const MORTAR: [u8; 3] = [168, 162, 150];
const GROUT: [u8; 3] = [62, 60, 56];

impl Pattern {
    pub const ALL: [Pattern; 5] = [
        Pattern::Plain,
        Pattern::Brick,
        Pattern::Stone,
        Pattern::Planks,
        Pattern::Tiles,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Pattern::Plain => "plain",
            Pattern::Brick => "brick",
            Pattern::Stone => "stone",
            Pattern::Planks => "planks",
            Pattern::Tiles => "tiles",
        }
    }

    /// The pattern as a `side` x `side` opaque image.
    pub fn image(self, side: u32) -> Rgba8 {
        let u = (side / 16).max(1);
        let mut data = Vec::with_capacity((side * side * 4) as usize);
        for y in 0..side {
            for x in 0..side {
                let rgb = match self {
                    Pattern::Plain => [255; 3],
                    Pattern::Brick => grid(
                        (x, y, side),
                        (8 * u, 4 * u, 4 * u),
                        MORTAR,
                        [[150, 64, 46]; 2],
                    ),
                    Pattern::Stone => grid(
                        (x, y, side),
                        (8 * u, 8 * u, 3 * u),
                        GROUT,
                        [[130, 126, 116], [118, 114, 106]],
                    ),
                    Pattern::Planks => planks(x, y, side),
                    Pattern::Tiles => grid(
                        (x, y, side),
                        (4 * u, 4 * u, 0),
                        GROUT,
                        [[112, 108, 98], [88, 86, 80]],
                    ),
                };
                data.extend([rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        Rgba8 {
            size: Size::new(side, side),
            data,
        }
    }
}

/// Cells of `w` x `h` with rows shifted by `shift`, joints one texel
/// in 16 wide in `joint`, cells alternating between two colors, each
/// cell and texel a little different.
fn grid(
    (x, y, side): (u32, u32, u32),
    (w, h, shift): (u32, u32, u32),
    joint: [u8; 3],
    colors: [[u8; 3]; 2],
) -> [u8; 3] {
    let row = y / h;
    let xs = (x + (row % 2) * shift) % side;
    let col = xs / w;
    let width = (side / 64).max(1);
    if xs % w < width || y % h < width {
        return tint(joint, 0.9 + 0.1 * noise(x, y, 7));
    }
    let cell = 0.85 + 0.3 * noise(col, row, 3);
    let texel = 0.94 + 0.12 * noise(x, y, 5);
    tint(colors[((row + col) % 2) as usize], cell * texel)
}

/// Vertical planks a quarter of the side wide, dark seams, grain.
fn planks(x: u32, y: u32, side: u32) -> [u8; 3] {
    let w = (side / 4).max(1);
    let plank = x / w;
    if x.is_multiple_of(w) {
        return [52, 34, 22];
    }
    let grain = 0.88 + 0.12 * noise(x, y / 4 + plank * 7, 11);
    tint([142, 98, 60], (0.85 + 0.25 * noise(plank, 0, 13)) * grain)
}

/// `c` scaled by `f`, kept in range.
fn tint(c: [u8; 3], f: f32) -> [u8; 3] {
    c.map(|v| (f32::from(v) * f).round().clamp(0.0, 255.0) as u8)
}

/// A repeatable pseudo-random value in 0..1 for (x, y, seed).
fn noise(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(2_147_483_647));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}
