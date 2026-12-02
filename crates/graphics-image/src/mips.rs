//! Mipmap chains: each level half the last (at least 1 pixel a side),
//! every pixel the average of up to four, averaged in linear light so
//! textures do not darken with distance.

use crate::{Rgba8, Size};

/// `base` and every smaller level down to 1x1.
pub fn mip_chain(base: &Rgba8) -> Vec<Rgba8> {
    let mut chain = vec![base.clone()];
    while let Some(last) = chain.last()
        && (last.size.width > 1 || last.size.height > 1)
    {
        let next = half(last);
        chain.push(next);
    }
    chain
}

/// The next level: a 2x2 box filter (edges repeated for odd sides).
fn half(src: &Rgba8) -> Rgba8 {
    let (w, h) = (src.size.width, src.size.height);
    let size = Size::new((w / 2).max(1), (h / 2).max(1));
    let at =
        |x: u32, y: u32, c: usize| src.data[((y.min(h - 1) * w + x.min(w - 1)) * 4) as usize + c];
    let mut data = Vec::with_capacity(size.pixels() as usize * 4);
    for y in 0..size.height {
        for x in 0..size.width {
            let corners = [
                (2 * x, 2 * y),
                (2 * x + 1, 2 * y),
                (2 * x, 2 * y + 1),
                (2 * x + 1, 2 * y + 1),
            ];
            for c in 0..4 {
                let sum: f32 = corners
                    .iter()
                    .map(|&(cx, cy)| to_linear(at(cx, cy, c), c))
                    .sum();
                data.push(from_linear(sum / 4.0, c));
            }
        }
    }
    Rgba8 { size, data }
}

/// A channel in linear light (0..1): sRGB decoded, alpha (3) as is.
fn to_linear(v: u8, channel: usize) -> f32 {
    let s = f32::from(v) / 255.0;
    match channel {
        3 => s,
        _ if s <= 0.04045 => s / 12.92,
        _ => ((s + 0.055) / 1.055).powf(2.4),
    }
}

/// Back from linear light to an sRGB-encoded channel (alpha as is).
fn from_linear(l: f32, channel: usize) -> u8 {
    let s = match channel {
        3 => l,
        _ if l <= 0.003_130_8 => l * 12.92,
        _ => 1.055 * l.powf(1.0 / 2.4) - 0.055,
    };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}
