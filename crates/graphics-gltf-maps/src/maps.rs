//! A material's texture maps: the GLB's images decoded once (PNG or
//! JPEG), each map the image its texture names, through TEXCOORD_0.

use std::sync::Arc;

use graphics_image::{Rgba8, Size};

use crate::bake::{scaled, strengthened};

/// A mesh's maps, each an image (shared when two maps name one); None
/// where its material has no such texture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Maps {
    /// Base color, sRGB; multiplies the base color factor.
    pub base: Option<Arc<Rgba8>>,
    /// Roughness in green, metallic in blue; multiplies the factors.
    pub metal_rough: Option<Arc<Rgba8>>,
    /// Emissive light, sRGB; multiplies the emissive factor.
    pub emissive: Option<Arc<Rgba8>>,
    /// Tangent-space normals, the material's scale applied.
    pub normal: Option<Arc<Rgba8>>,
    /// Occlusion in red, the material's strength applied.
    pub occlusion: Option<Arc<Rgba8>>,
}

impl Maps {
    pub fn is_empty(&self) -> bool {
        self.images().iter().all(Option::is_none)
    }

    /// The images in the renderer's order (graphics-maps' MAP_KINDS):
    /// base color, metal-roughness, emissive, normal, occlusion.
    pub fn images(&self) -> [Option<&Rgba8>; 5] {
        [
            &self.base,
            &self.metal_rough,
            &self.emissive,
            &self.normal,
            &self.occlusion,
        ]
        .map(|m| m.as_deref())
    }
}

/// Every image in the GLB, decoded, in its order.
pub fn decode(doc: &gltf::Document, blob: &[u8]) -> Result<Vec<Arc<Rgba8>>, String> {
    doc.images()
        .map(|img| {
            image(&img, blob)
                .map(Arc::new)
                .map_err(|e| format!("image {}: {e}", img.index()))
        })
        .collect()
}

/// One image from the GLB's own buffer.
fn image(img: &gltf::Image, blob: &[u8]) -> Result<Rgba8, String> {
    let gltf::image::Source::View { view, mime_type } = img.source() else {
        return Err(
            "images outside the GLB's own are not supported (use a .glb with its images in it)"
                .into(),
        );
    };
    let format = match mime_type {
        "image/png" => image::ImageFormat::Png,
        "image/jpeg" => image::ImageFormat::Jpeg,
        other => return Err(format!("{other}, where only PNG and JPEG are read")),
    };
    let bytes = blob
        .get(view.offset()..view.offset() + view.length())
        .ok_or("its bytes are outside the GLB's buffer")?;
    let decoded = image::load_from_memory_with_format(bytes, format)
        .map_err(|e| format!("{mime_type} that does not decode ({e})"))?
        .to_rgba8();
    let size = Size::new(decoded.width(), decoded.height());
    Rgba8::new(size, decoded.into_raw())
}

/// `material`'s maps from the decoded `images`.
pub fn of(material: &gltf::Material, images: &[Arc<Rgba8>]) -> Result<Maps, String> {
    let pbr = material.pbr_metallic_roughness();
    // each texture as (its image, its texture coordinate set)
    let at = |t: &gltf::Texture, set: u32| (t.source().index(), set);
    let pick = |what: &str, at: Option<(usize, u32)>| read_map(images, what, at);
    let normal = material.normal_texture();
    let occlusion = material.occlusion_texture();
    let maps = Maps {
        base: pick(
            "base color",
            pbr.base_color_texture()
                .map(|t| at(&t.texture(), t.tex_coord())),
        )?,
        metal_rough: pick(
            "metal-roughness",
            pbr.metallic_roughness_texture()
                .map(|t| at(&t.texture(), t.tex_coord())),
        )?,
        emissive: pick(
            "emissive",
            material
                .emissive_texture()
                .map(|t| at(&t.texture(), t.tex_coord())),
        )?,
        normal: pick(
            "normal",
            normal.as_ref().map(|t| at(&t.texture(), t.tex_coord())),
        )?
        .map(|img| scaled(img, normal.as_ref().map_or(1.0, |t| t.scale()))),
        occlusion: pick(
            "occlusion",
            occlusion.as_ref().map(|t| at(&t.texture(), t.tex_coord())),
        )?
        .map(|img| strengthened(img, occlusion.as_ref().map_or(1.0, |t| t.strength()))),
    };
    if maps.base.is_some() && material.alpha_mode() != gltf::material::AlphaMode::Opaque {
        return Err("a base color map with alpha (BLEND or MASK) is not supported yet".into());
    }
    Ok(maps)
}

/// The image a map reads, if it has one (`at`: its image and texture
/// coordinate set): TEXCOORD_0 only.
fn read_map(
    images: &[Arc<Rgba8>],
    what: &str,
    at: Option<(usize, u32)>,
) -> Result<Option<Arc<Rgba8>>, String> {
    let Some((k, set)) = at else { return Ok(None) };
    if set != 0 {
        return Err(format!(
            "the {what} map reads TEXCOORD_{set}, where only TEXCOORD_0 is read"
        ));
    }
    images
        .get(k)
        .cloned()
        .map(Some)
        .ok_or(format!("the {what} map's image {k} is missing"))
}
