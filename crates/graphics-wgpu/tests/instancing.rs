//! The instancing scene offscreen: a field of cubes in one draw, the
//! same picture demos/03-instancing.xtl draws from X_eTaL.

mod common;

use common::{golden, gpu};
use graphics_image::{Size, Tolerance};
use graphics_wgpu::{FieldParams, Renderer, Scene, SceneParams, render};

fn params(count: usize, time: f64) -> SceneParams {
    SceneParams {
        field: FieldParams {
            count,
            time,
            tenth: None,
        },
        ..Default::default()
    }
}

#[test]
fn a_thousand_cubes_at_the_start_match_their_golden() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(320, 240);
    let img = render(&gpu, Scene::Instancing, size, params(1000, 0.0)).unwrap();
    let tolerance = Tolerance {
        channel: 8,
        pixels: size.pixels() / 200,
    };
    golden()
        .check("instancing-1000", gpu.backend().name(), &img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_field_counts_every_row_then_a_tenth_and_draws_once() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(&gpu, graphics_wgpu::FORMAT);
    let size = Size::new(64, 48);
    let target = graphics_wgpu::depth_view(&gpu, size);
    let color = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: graphics_wgpu::extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: graphics_wgpu::FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = color.create_view(&Default::default());
    let mut frame = |p: SceneParams| {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let cost = renderer.encode(
            &gpu,
            (Scene::Instancing, p),
            (&view, &target, size),
            &mut encoder,
        );
        gpu.queue.submit([encoder.finish()]);
        cost
    };
    let camera = 192;
    let all = frame(params(100, 0.0));
    assert_eq!((all.draw_calls, all.bytes_uploaded), (1, 100 * 32 + camera));
    let mut tenth = params(100, 0.1);
    tenth.field.tenth = Some(3);
    assert_eq!(frame(tenth).bytes_uploaded, 10 * 32 + camera);
    // a new count sends every row, whatever the mode
    tenth.field.count = 1000;
    assert_eq!(frame(tenth).bytes_uploaded, 1000 * 32 + camera);
}

/// Pixels of `img` that differ from its top-left pixel (the background
/// above the field) by more than a little in some channel.
fn drawn(img: &graphics_image::Rgba8) -> usize {
    let background = &img.data[..4];
    let differs = |p: &[u8]| p.iter().zip(background).any(|(a, b)| a.abs_diff(*b) > 8);
    img.data.chunks(4).filter(|p| differs(p)).count()
}

#[test]
fn a_hundred_thousand_cubes_are_drawn_not_clipped_away() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(960, 720);
    let img = render(&gpu, Scene::Instancing, size, params(100_000, 0.0)).unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../work/instancing");
    std::fs::create_dir_all(&path).unwrap();
    graphics_image::save_png(&img, &path.join("field-100000.png")).unwrap();
    // past the far plane none is drawn; seen whole, each cube is about
    // a pixel and a quarter of the frame differs from the background
    let pixels = drawn(&img);
    assert!(pixels as u64 > size.pixels() / 10, "{pixels} pixels drawn");
}

/// `img` averaged down by 2 on each side (2 by 2 pixels into one).
fn halved(img: &graphics_image::Rgba8) -> graphics_image::Rgba8 {
    let (w, h) = (img.size.width / 2, img.size.height / 2);
    let at =
        |x: u32, y: u32, c: usize| u32::from(img.data[((y * img.size.width + x) * 4) as usize + c]);
    let data = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            (0..4).map(move |c| {
                let sum = at(2 * x, 2 * y, c) + at(2 * x + 1, 2 * y, c);
                ((sum + at(2 * x, 2 * y + 1, c) + at(2 * x + 1, 2 * y + 1, c) + 2) / 4) as u8
            })
        })
        .collect();
    graphics_image::Rgba8::new(Size::new(w, h), data).unwrap()
}

/// The mean difference, per channel, of two pictures of one size.
fn mean_difference(a: &graphics_image::Rgba8, b: &graphics_image::Rgba8) -> f64 {
    let total: u64 = a
        .data
        .iter()
        .zip(&b.data)
        .map(|(x, y)| u64::from(x.abs_diff(*y)))
        .sum();
    total as f64 / a.data.len() as f64
}

#[test]
fn a_hundred_thousand_cubes_shimmer_little() {
    let Some(gpu) = gpu() else { return };
    let size = Size::new(480, 360);
    let frame = render(&gpu, Scene::Instancing, size, params(100_000, 0.0)).unwrap();
    let twice = Size::new(2 * size.width, 2 * size.height);
    let reference = halved(&render(&gpu, Scene::Instancing, twice, params(100_000, 0.0)).unwrap());
    // one sample a pixel hits a cube or misses it (moire); antialiased,
    // the frame is close to the one drawn at twice the size, averaged
    let difference = mean_difference(&frame, &reference);
    assert!(difference < 3.5, "mean difference {difference:.2}");
}
