//! X_eTaL's arrays (Floats and Ints) checked and turned into what the
//! renderer takes. No GPU: every refusal is a message saying why.

use glam::Vec3;
use graphics_math::{Sprite, SpriteKind, Vertex};

/// Floats a lit mesh vertex: x y z, normal x y z, r g b, u v, layer.
pub const MESH_FLOATS: usize = 12;
/// Floats a flat vertex: x y (clip space), r g b.
pub const FLAT_FLOATS: usize = 5;
/// Texture layers a lit vertex may name (graphics-math's materials).
const LAYERS: f64 = 5.0;

/// Flat vertices, a whole number of triangles (at least one).
pub fn flat_vertices(floats: &[f64]) -> Result<Vec<[f32; 5]>, String> {
    let per = FLAT_FLOATS * 3;
    if floats.is_empty() || !floats.len().is_multiple_of(per) {
        return Err(format!(
            "flat vertices: {} Floats is not a whole number of triangles ({FLAT_FLOATS} a vertex, {per} a triangle)",
            floats.len()
        ));
    }
    Ok(floats
        .as_chunks::<FLAT_FLOATS>()
        .0
        .iter()
        .map(|c| c.map(|f| f as f32))
        .collect())
}

/// Lit mesh vertices, MESH_FLOATS each; the layer a whole number of a
/// material.
pub fn vertices(floats: &[f64]) -> Result<Vec<Vertex>, String> {
    if floats.is_empty() || !floats.len().is_multiple_of(MESH_FLOATS) {
        return Err(format!(
            "mesh vertices: {} Floats is not a whole number of vertices ({MESH_FLOATS} a vertex)",
            floats.len()
        ));
    }
    let f = |c: &[f64; MESH_FLOATS], at: usize| c[at] as f32;
    floats
        .as_chunks::<MESH_FLOATS>()
        .0
        .iter()
        .enumerate()
        .map(|(n, c)| {
            let layer = c[11];
            if layer.fract() != 0.0 || !(0.0..LAYERS).contains(&layer) {
                return Err(format!(
                    "mesh vertex {n}: layer {layer} is not a material (0 to {})",
                    LAYERS - 1.0
                ));
            }
            Ok(Vertex {
                position: [f(c, 0), f(c, 1), f(c, 2)],
                normal: [f(c, 3), f(c, 4), f(c, 5)],
                color: [f(c, 6), f(c, 7), f(c, 8)],
                uv: [f(c, 9), f(c, 10)],
                layer: layer as u32,
            })
        })
        .collect()
}

/// Triangle indices into `count` vertices, as 16-bit indices.
pub fn indices(ints: &[i64], count: usize) -> Result<Vec<u16>, String> {
    if ints.is_empty() || !ints.len().is_multiple_of(3) {
        return Err(format!(
            "mesh indices: {} is not a whole number of triangles (3 a triangle)",
            ints.len()
        ));
    }
    ints.iter()
        .map(|&i| match u16::try_from(i) {
            Ok(i16) if (i16 as usize) < count => Ok(i16),
            _ => Err(format!(
                "mesh indices: {count} vertices, index {i} is out of range"
            )),
        })
        .collect()
}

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
