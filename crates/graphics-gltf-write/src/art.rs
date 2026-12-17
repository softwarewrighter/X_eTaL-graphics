//! The fixture's four images, 64 texels a side, made from formulas:
//! a checker of orange and cream tiles; occlusion, roughness and
//! metallic packed in one (dark grout lines; the left half a smooth
//! metal, the right a rough dielectric); a cyan ring that glows (JPEG);
//! and a dome a tile as a normal map (+x right, +y up).

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbImage, RgbaImage};

const SIDE: u32 = 64;
/// Texels a tile a side (8 tiles a side).
const TILE: u32 = 8;

/// The images as encoded bytes and their MIME types, in texture order:
/// base color, occlusion-roughness-metallic, emissive, normal.
pub fn images() -> Vec<(Vec<u8>, &'static str)> {
    let png = |img: RgbaImage| {
        (
            encode(DynamicImage::ImageRgba8(img), ImageFormat::Png),
            "image/png",
        )
    };
    vec![
        png(RgbaImage::from_fn(SIDE, SIDE, |x, y| {
            let cream = (x / TILE + y / TILE).is_multiple_of(2);
            image::Rgba(if cream {
                [236, 222, 188, 255]
            } else {
                [224, 112, 48, 255]
            })
        })),
        png(RgbaImage::from_fn(SIDE, SIDE, |x, y| {
            let grout = x % TILE == 0 || y % TILE == 0;
            let occlusion = if grout { 110 } else { 255 };
            let (rough, metal) = if x < SIDE / 2 { (64, 255) } else { (204, 0) };
            image::Rgba([occlusion, rough, metal, 255])
        })),
        (
            encode(
                DynamicImage::ImageRgb8(RgbImage::from_fn(SIDE, SIDE, ring)),
                ImageFormat::Jpeg,
            ),
            "image/jpeg",
        ),
        png(RgbaImage::from_fn(SIDE, SIDE, dome)),
    ]
}

/// The emissive ring: cyan between 18 and 24 texels from the middle.
fn ring(x: u32, y: u32) -> image::Rgb<u8> {
    let (dx, dy) = (x as f32 + 0.5 - 32.0, y as f32 + 0.5 - 32.0);
    let r = (dx * dx + dy * dy).sqrt();
    image::Rgb(if (18.0..24.0).contains(&r) {
        [40, 220, 255]
    } else {
        [0, 0, 0]
    })
}

/// A dome a 16-texel cell: its normal, +x right and +y up the image.
fn dome(x: u32, y: u32) -> image::Rgba<u8> {
    let cell = 16.0;
    let (u, v) = (
        (x as f32 + 0.5) % cell / cell * 2.0 - 1.0,
        (y as f32 + 0.5) % cell / cell * 2.0 - 1.0,
    );
    let r2 = u * u + v * v;
    // a sphere's cap inside the circle, flat outside; v grows downward
    let n = match r2 < 0.8 {
        true => [u, -v, (1.0 - r2).sqrt()],
        false => [0.0, 0.0, 1.0],
    };
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let c = |a: f32| ((a / len * 0.5 + 0.5) * 255.0).round() as u8;
    image::Rgba([c(n[0]), c(n[1]), c(n[2]), 255])
}

fn encode(img: DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, format).unwrap_or_default();
    out.into_inner()
}
