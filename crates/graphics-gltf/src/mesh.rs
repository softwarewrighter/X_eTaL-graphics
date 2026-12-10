//! A glTF mesh read: its primitives' triangles as one list, colored by
//! their materials' base colors (linear, as the targets expect), its
//! surface their metal-roughness, alpha and emissive light.

use graphics_math::{Indices, Surface, Vertex};

use crate::ModelMesh;

/// Mesh `mesh` from the GLB's binary chunk `blob`.
pub(crate) fn read(mesh: &gltf::Mesh, blob: &[u8]) -> Result<ModelMesh, String> {
    let name = format!("mesh {} ({})", mesh.index(), mesh.name().unwrap_or(""));
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let mut surfaces = Vec::new();
    for p in mesh.primitives() {
        if p.mode() != gltf::mesh::Mode::Triangles {
            return Err(format!(
                "{name}: {:?}, where only triangles are read",
                p.mode()
            ));
        }
        if p.morph_targets().len() > 0 {
            return Err(format!("{name}: morph targets are not supported yet"));
        }
        let reader = p.reader(|_| Some(blob));
        let positions = reader
            .read_positions()
            .ok_or(format!("{name}: no POSITION"))?;
        let normals = reader.read_normals().ok_or(format!("{name}: no NORMAL"))?;
        let material = p.material();
        let [r, g, b, _] = material.pbr_metallic_roughness().base_color_factor();
        let first = vertices.len() as u32;
        vertices.extend(positions.zip(normals).map(|(position, normal)| Vertex {
            position,
            normal,
            color: [r, g, b],
            uv: [0.0, 0.0],
            layer: 0,
        }));
        let count = vertices.len() as u32 - first;
        match reader.read_indices() {
            Some(list) => indices.extend(list.into_u32().map(|i| first + i)),
            None => indices.extend(first..first + count),
        }
        surfaces.push(surface(&material));
    }
    let surface = surfaces.first().copied().unwrap_or_default();
    if surfaces.iter().any(|s| *s != surface) {
        return Err(format!(
            "{name}: its primitives' materials differ beyond their colors, which is not supported yet"
        ));
    }
    Ok(ModelMesh {
        vertices,
        indices: Indices::fitting(indices),
        surface,
    })
}

/// A material's surface: emissive times its strength as glow, metallic,
/// roughness, and alpha as its alpha mode reads it (opaque: 1; mask: 1
/// or 0 at the cutoff; blend: the base color's alpha).
fn surface(material: &gltf::Material) -> Surface {
    let strength = material.emissive_strength().unwrap_or(1.0);
    let pbr = material.pbr_metallic_roughness();
    let a = pbr.base_color_factor()[3];
    let alpha = match material.alpha_mode() {
        gltf::material::AlphaMode::Opaque => 1.0,
        gltf::material::AlphaMode::Mask => {
            f32::from(u8::from(a >= material.alpha_cutoff().unwrap_or(0.5)))
        }
        gltf::material::AlphaMode::Blend => a,
    };
    Surface {
        glow: material.emissive_factor().map(|c| c * strength),
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        alpha,
        shaded: true,
    }
}
