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
