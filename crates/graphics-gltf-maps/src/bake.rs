//! A normal map's scale and an occlusion map's strength, applied to a
//! copy of the image when they are not 1 (so the shader reads them as
//! they are).

use std::sync::Arc;

use graphics_image::Rgba8;

/// `img`'s normals with x and y times `scale` (glTF's normalTexture
/// scale), renormalized.
pub(crate) fn scaled(img: Arc<Rgba8>, scale: f32) -> Arc<Rgba8> {
    if scale == 1.0 {
        return img;
    }
    let unit = |c: u8| f32::from(c) / 255.0 * 2.0 - 1.0;
    let byte = |v: f32| ((v * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
    let mut out = (*img).clone();
    for px in out.data.chunks_mut(4) {
        let n = [unit(px[0]) * scale, unit(px[1]) * scale, unit(px[2])];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        for c in 0..3 {
            px[c] = byte(n[c] / len);
        }
    }
    Arc::new(out)
}

/// `img`'s occlusion (red) at `strength` (glTF's occlusionTexture
/// strength): 1 + strength * (occlusion - 1).
pub(crate) fn strengthened(img: Arc<Rgba8>, strength: f32) -> Arc<Rgba8> {
    if strength == 1.0 {
        return img;
    }
    let mut out = (*img).clone();
    for px in out.data.chunks_mut(4) {
        let o = f32::from(px[0]) / 255.0;
        px[0] = ((1.0 + strength * (o - 1.0)) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    Arc::new(out)
}
