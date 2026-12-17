//! A glTF mesh read: its primitives' triangles as one list, colored by
//! their materials' base colors (linear, as the targets expect), with
//! their texture coordinates and tangents; its surface their
//! metal-roughness, alpha and emissive light, its maps their textures,
//! its influences their joints and weights.

use std::sync::Arc;

use graphics_image::Rgba8;
use graphics_math::{Indices, Surface, Vertex};

use crate::{Maps, ModelMesh};

/// Mesh `mesh` from the GLB's binary chunk `blob`, its maps from the
/// decoded `images`.
pub(crate) fn read(
    mesh: &gltf::Mesh,
    blob: &[u8],
    images: &[Arc<Rgba8>],
) -> Result<ModelMesh, String> {
    let name = format!("mesh {} ({})", mesh.index(), mesh.name().unwrap_or(""));
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let (mut looks, mut weighted) = (Vec::new(), Vec::new());
    for p in mesh.primitives() {
        let (more, list, look) = primitive(&p, blob, images).map_err(|e| format!("{name}: {e}"))?;
        let first = vertices.len() as u32;
        vertices.extend(more);
        indices.extend(list.into_iter().map(|i| first + i));
        looks.push(look);
        weighted.push(crate::skins::influences(&p, blob).map_err(|e| format!("{name}: {e}"))?);
    }
    let influences = match weighted.iter().all(Option::is_some) && !weighted.is_empty() {
        true => Some(weighted.into_iter().flatten().flatten().collect()),
        false if weighted.iter().all(Option::is_none) => None,
        false => {
            return Err(format!(
                "{name}: some of its primitives have JOINTS_0 and some do not"
            ));
        }
    };
    let (surface, maps) = looks.first().cloned().unwrap_or_default();
    if looks.iter().any(|l| l.0 != surface || l.1 != maps) {
        return Err(format!(
            "{name}: its primitives' materials differ beyond their colors, which is not supported yet"
        ));
    }
    Ok(ModelMesh {
        vertices,
        indices: Indices::fitting(indices),
        surface,
        maps,
        influences,
    })
}

/// A primitive read: its vertices, indices, and its material's look.
type Primitive = (Vec<Vertex>, Vec<u32>, (Surface, Maps));

/// A primitive's vertices (colored by its material's base color), its
/// indices from 0, and its material's surface and maps.
fn primitive(p: &gltf::Primitive, blob: &[u8], images: &[Arc<Rgba8>]) -> Result<Primitive, String> {
    if p.mode() != gltf::mesh::Mode::Triangles {
        return Err(format!("{:?}, where only triangles are read", p.mode()));
    }
    if p.morph_targets().len() > 0 {
        return Err("morph targets are not supported yet".into());
    }
    let reader = p.reader(|_| Some(blob));
    let positions = reader.read_positions().ok_or("no POSITION")?;
    let normals = reader.read_normals().ok_or("no NORMAL")?;
    let material = p.material();
    let maps = graphics_gltf_maps::of(&material, images)?;
    let mut uvs = reader.read_tex_coords(0).map(|t| t.into_f32());
    if uvs.is_none() && !maps.is_empty() {
        return Err("its material has maps but it has no TEXCOORD_0".into());
    }
    let mut tangents = reader.read_tangents();
    let [r, g, b, _] = material.pbr_metallic_roughness().base_color_factor();
    let mut vertices: Vec<Vertex> = positions
        .zip(normals)
        .map(|(position, normal)| Vertex {
            position,
            normal,
            color: [r, g, b],
            uv: uvs.as_mut().and_then(Iterator::next).unwrap_or_default(),
            layer: 0,
            tangent: tangents
                .as_mut()
                .and_then(Iterator::next)
                .unwrap_or_default(),
        })
        .collect();
    let count = vertices.len() as u32;
    let indices: Vec<u32> = match reader.read_indices() {
        Some(list) => list.into_u32().collect(),
        None => (0..count).collect(),
    };
    if maps.normal.is_some() && reader.read_tangents().is_none() {
        crate::tangents::compute(&mut vertices, &indices);
    }
    Ok((vertices, indices, (surface(&material), maps)))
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
