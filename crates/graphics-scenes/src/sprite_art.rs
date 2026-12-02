//! The sprites' art, original pictures drawn in code: a lamp, a barrel
//! and a potted plant, each on a clear background and standing on the
//! image's bottom row. Alpha is cut-out (0 or 255), drawn with an alpha
//! test, so sprites need no sorting.

use graphics_image::{Rgba8, Size};
use graphics_math::SpriteKind;

/// Every kind, in layer order.
pub const SPRITE_KINDS: [SpriteKind; 3] = [SpriteKind::Lamp, SpriteKind::Barrel, SpriteKind::Plant];

/// A sprite's width and height in meters.
pub fn sprite_size(kind: SpriteKind) -> (f32, f32) {
    match kind {
        SpriteKind::Lamp => (0.7, 1.9),
        SpriteKind::Barrel => (0.8, 1.0),
        SpriteKind::Plant => (0.9, 1.2),
    }
}

/// The kind's picture, `side` x `side`.
pub fn sprite_image(kind: SpriteKind, side: u32) -> Rgba8 {
    let mut data = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            // meters from the base's middle: x across, y up (the image is
            // stretched to the sprite's size, so drawn this way shapes
            // keep their proportions)
            let (w, h) = sprite_size(kind);
            let mx = ((x as f32 + 0.5) / side as f32 - 0.5) * w;
            let my = (1.0 - (y as f32 + 0.5) / side as f32) * h;
            let rgb = match kind {
                SpriteKind::Lamp => lamp(mx, my),
                SpriteKind::Barrel => barrel(mx, my),
                SpriteKind::Plant => plant(mx, my),
            };
            match rgb {
                Some(c) => data.extend([c[0], c[1], c[2], 255]),
                None => data.extend([0; 4]),
            }
        }
    }
    Rgba8 {
        size: Size::new(side, side),
        data,
    }
}

/// A glowing globe on an iron pole with a foot (0.7 x 1.9 m).
fn lamp(x: f32, y: f32) -> Option<[u8; 3]> {
    let r = (x * x + (y - 1.62).powi(2)).sqrt();
    if r < 0.22 {
        let glow = 1.0 - r / 0.22 * 0.35;
        return Some([255, (235.0 * glow) as u8, (150.0 * glow) as u8]);
    }
    let pole = x.abs() < 0.035 && y < 1.45;
    let foot = x.abs() < 0.2 && y < 0.07;
    (pole || foot).then_some([58, 56, 60])
}

/// A wooden barrel (0.8 x 1.0 m), wider in the middle, with staves and
/// two iron bands.
fn barrel(x: f32, y: f32) -> Option<[u8; 3]> {
    let half = 0.3 + 0.06 * (y * std::f32::consts::PI).sin();
    if x.abs() > half || y > 0.97 {
        return None;
    }
    if (0.18..0.24).contains(&y) || (0.75..0.81).contains(&y) {
        return Some([92, 92, 98]);
    }
    let across = x / half;
    let stave = ((across + 1.0) * 4.0).fract() < 0.1;
    let shade = 1.0 - 0.45 * across.abs();
    let wood = if stave {
        [70.0, 44.0, 24.0]
    } else {
        [150.0, 98.0, 52.0]
    };
    Some(wood.map(|c| (c * shade) as u8))
}

/// Leaves (overlapping ellipses) over a clay pot (0.9 x 1.2 m).
fn plant(x: f32, y: f32) -> Option<[u8; 3]> {
    if y < 0.36 {
        let half = 0.13 + 0.07 * y / 0.36;
        return (x.abs() < half).then_some([176, 92, 58]);
    }
    let leaves = [
        (0.0, 0.72, 0.16, 0.34),
        (-0.22, 0.6, 0.2, 0.1),
        (0.22, 0.58, 0.2, 0.1),
        (-0.1, 0.98, 0.09, 0.2),
        (0.12, 0.95, 0.09, 0.21),
    ];
    let hit = leaves
        .iter()
        .position(|&(cx, cy, rx, ry)| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) < 1.0)?;
    let tone = [[52, 122, 58], [64, 140, 66], [44, 108, 50]];
    Some(tone[hit % 3])
}
