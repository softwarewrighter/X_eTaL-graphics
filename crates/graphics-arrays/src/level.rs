//! Levels: cell codes, cell light, sprites.

use glam::Vec3;
use graphics_math::{Sprite, SpriteKind};

/// Cell codes as bytes: 0 open, 1 to 4 a wall material.
pub fn cells(ints: &[i64]) -> Result<Vec<u8>, String> {
    ints.iter()
        .map(|&c| {
            u8::try_from(c).map_err(|_| format!("cell code {c}: 0 is open, 1 to 4 a wall material"))
        })
        .collect()
}

/// Cell light, 0 to 1, as bytes (0 to 255).
pub fn light(floats: &[f64]) -> Result<Vec<u8>, String> {
    floats
        .iter()
        .map(|&l| match (0.0..=1.0).contains(&l) {
            true => Ok((l * 255.0).round() as u8),
            false => Err(format!("cell light {l}: each must be from 0 to 1")),
        })
        .collect()
}

/// Sprites from x, z, kind triples, standing on the floor.
pub fn sprites(floats: &[f64]) -> Result<Vec<Sprite>, String> {
    if !floats.len().is_multiple_of(3) {
        return Err(format!(
            "sprites: {} Floats is not a whole number of sprites (x, z, kind each)",
            floats.len()
        ));
    }
    let kinds = [SpriteKind::Lamp, SpriteKind::Barrel, SpriteKind::Plant];
    floats
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| {
            let kind = kinds
                .into_iter()
                .find(|k| *k as u32 as f64 == c[2])
                .ok_or(format!(
                    "sprite kind {}: 0 is a lamp, 1 a barrel, 2 a plant",
                    c[2]
                ))?;
            let position = Vec3::new(c[0] as f32, 0.0, c[1] as f32);
            Ok(Sprite { position, kind })
        })
        .collect()
}
