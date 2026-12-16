//! Meshes: flat (clip space) and lit vertices, and triangle indices.

use graphics_math::{Indices, Vertex};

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
                tangent: [0.0; 4],
            })
        })
        .collect()
}

/// Triangle indices into `count` vertices: 16-bit while they fit,
/// 32-bit for a larger mesh.
pub fn indices(ints: &[i64], count: usize) -> Result<Indices, String> {
    if ints.is_empty() || !ints.len().is_multiple_of(3) {
        return Err(format!(
            "mesh indices: {} is not a whole number of triangles (3 a triangle)",
            ints.len()
        ));
    }
    let all = ints
        .iter()
        .map(|&i| match u32::try_from(i) {
            Ok(at) if (at as usize) < count => Ok(at),
            _ => Err(format!(
                "mesh indices: {count} vertices, index {i} is out of range"
            )),
        })
        .collect::<Result<Vec<u32>, String>>()?;
    Ok(Indices::fitting(all))
}

/// Light a mesh or a set of instances gives off: red green blue, each
/// a finite number, 0 or more (0 0 0 is none).
pub fn glow(floats: &[f64]) -> Result<[f32; 3], String> {
    let &[r, g, b] = floats else {
        return Err(format!(
            "glow: {} Floats, where it takes 3 (red green blue)",
            floats.len()
        ));
    };
    if [r, g, b].iter().any(|c| !c.is_finite() || *c < 0.0) {
        return Err(format!(
            "glow: {r} {g} {b}: each must be a number, 0 or more"
        ));
    }
    Ok([r as f32, g as f32, b as f32])
}
