//! A glTF mesh read: its primitives' triangles as one list, colored by
//! their materials' base colors (linear, as the targets expect), giving
//! off their emissive light.

use graphics_math::{Indices, Vertex};

use crate::ModelMesh;

/// Mesh `mesh` from the GLB's binary chunk `blob`.
pub(crate) fn read(mesh: &gltf::Mesh, blob: &[u8]) -> Result<ModelMesh, String> {
    let name = format!("mesh {} ({})", mesh.index(), mesh.name().unwrap_or(""));
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let mut glows = Vec::new();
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
        glows.push(glow(&material));
    }
    let glow = glows.first().copied().unwrap_or_default();
    if glows.iter().any(|g| *g != glow) {
        return Err(format!(
            "{name}: its primitives glow differently, which is not supported yet"
        ));
    }
    Ok(ModelMesh {
        vertices,
        indices: Indices::fitting(indices),
        glow,
    })
}

/// The light a material gives off: emissive, times its strength.
fn glow(material: &gltf::Material) -> [f32; 3] {
    let strength = material.emissive_strength().unwrap_or(1.0);
    material.emissive_factor().map(|c| c * strength)
}
