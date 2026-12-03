//! A finished frame copied onto a window's format (Blit) keeps its
//! pixels: the same size exactly, a larger one scaled.

mod common;

use common::{golden, gpu};
use graphics_image::{Rgba8, Size, Tolerance};
use graphics_wgpu::{Blit, FORMAT, Gpu, Readback, Scene, SceneParams, extent, render};

/// A texture of `size` in `format` with `usage`.
fn texture(
    gpu: &Gpu,
    size: Size,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("blit test"),
        size: extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

/// `img` blitted onto a BGRA sRGB texture (a Metal window's format) of
/// `size`, read back.
fn blitted(gpu: &Gpu, img: &Rgba8, size: Size) -> Rgba8 {
    use wgpu::TextureUsages as U;
    let from = texture(gpu, img.size, FORMAT, U::TEXTURE_BINDING | U::COPY_DST);
    gpu.queue.write_texture(
        from.as_image_copy(),
        &img.data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(img.size.width * 4),
            rows_per_image: Some(img.size.height),
        },
        extent(img.size),
    );
    let format = wgpu::TextureFormat::Bgra8UnormSrgb;
    let to = texture(gpu, size, format, U::RENDER_ATTACHMENT | U::COPY_SRC);
    let blit = Blit::new(&gpu.device, format);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let (a, b) = (
        from.create_view(&Default::default()),
        to.create_view(&Default::default()),
    );
    blit.record(&gpu.device, &mut encoder, &a, &b);
    let readback = Readback::record(gpu, &to, &mut encoder);
    gpu.queue.submit([encoder.finish()]);
    readback.finish(gpu).unwrap()
}

fn triangle(gpu: &Gpu) -> Rgba8 {
    render(
        gpu,
        Scene::Triangle,
        Size::new(256, 256),
        SceneParams::default(),
    )
    .unwrap()
}

#[test]
fn a_frame_blitted_at_its_own_size_keeps_every_pixel() {
    let Some(gpu) = gpu() else { return };
    let img = triangle(&gpu);
    let out = blitted(&gpu, &img, img.size);
    let worst = img
        .data
        .iter()
        .zip(&out.data)
        .map(|(a, b)| a.abs_diff(*b))
        .max();
    assert!(worst <= Some(1), "largest channel difference {worst:?}");
    let tolerance = Tolerance {
        channel: 8,
        pixels: out.size.pixels() / 200,
    };
    golden()
        .check("triangle", gpu.backend().name(), &out, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_frame_blitted_larger_is_scaled_to_fill_it() {
    let Some(gpu) = gpu() else { return };
    let img = triangle(&gpu);
    let out = blitted(&gpu, &img, Size::new(512, 512));
    assert_eq!(out.size, Size::new(512, 512));
    let at = |m: &Rgba8, x: u32, y: u32| {
        let i = ((y * m.size.width + x) * 4) as usize;
        m.data[i..i + 4].to_vec()
    };
    // the background corner and the triangle's middle, at twice the size
    assert_eq!(at(&out, 1, 1), at(&img, 0, 0));
    let (mid, big) = (at(&img, 128, 128), at(&out, 256, 256));
    let off = mid
        .iter()
        .zip(&big)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap();
    assert!(off <= 4, "middle {mid:?} vs {big:?}");
}
