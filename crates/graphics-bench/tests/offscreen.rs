//! Cases drawn offscreen on the GPU under test (skipped without one).

use graphics_bench::{Environment, Setup, cases, offscreen};
use graphics_core::{Backend, Error};
use graphics_image::Size;
use graphics_wgpu::{FORMAT, Gpu, Renderer};

fn gpu() -> Option<Gpu> {
    match Gpu::new(Backend::Auto) {
        Ok(g) => Some(g),
        Err(Error::NoAdapter(b)) => {
            eprintln!("SKIP: no {b} adapter on this host");
            None
        }
        Err(e) => panic!("cannot open the GPU: {e}"),
    }
}

#[test]
fn a_case_measures_its_frames_with_one_draw_each() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(&gpu, FORMAT);
    let all = cases();
    let field = all
        .iter()
        .find(|c| c.name() == "instancing-100-tenth")
        .unwrap();
    let report = offscreen(&gpu, &mut renderer, *field, (Size::new(64, 48), 20)).unwrap();
    assert_eq!(report.timing.frames, 20);
    assert_eq!(report.draw_calls_per_frame, 1.0);
    // the camera (224 bytes) and a tenth of 100 rows (10 by 32 bytes)
    assert_eq!(report.bytes_uploaded_per_frame, 224.0 + 320.0);
    assert!(report.timing.mean_ms > 0.0);
}

#[test]
fn the_environment_names_the_gpu_and_the_setup() {
    let Some(gpu) = gpu() else { return };
    let setup = Setup {
        mode: "offscreen".into(),
        size: Size::new(64, 48),
        vsync: false,
        screen_shared: "unknown".into(),
        runner: "rust".into(),
        commit: "abc".into(),
    };
    let env = Environment::of(&gpu, setup);
    assert_eq!(env.gpu, gpu.adapter_name());
    assert_eq!(env.backend, gpu.backend().to_string());
    assert_eq!((env.width, env.height, env.samples), (64, 48, 4));
    assert!(!env.host.is_empty());
}
