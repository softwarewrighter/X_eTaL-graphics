//! The live demo's loop: open WebGPU on the canvas, then draw the
//! chosen scene every frame, a timing line each second.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use graphics_core::Backend;
use graphics_metrics::FrameClock;
use graphics_wgpu::{Frame, Gpu, Renderer, Scene, SceneParams, WindowSurface};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use web_time::Instant;

use crate::{clock, dom, page};

/// How fast the cube turns, as in the native demo.
const DEGREES_PER_SECOND: f32 = 45.0;

thread_local! {
    static SCENE: Cell<Scene> = const { Cell::new(Scene::Triangle) };
}

/// The repaint callback, kept where it can schedule itself again.
type Slot = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;

struct Live {
    gpu: Gpu,
    surface: WindowSurface,
    renderer: Renderer,
    canvas: HtmlCanvasElement,
    size: (u32, u32),
    clock: FrameClock,
}

#[wasm_bindgen(start)]
pub fn start() {
    dom::set_text("build", &page::build_text());
    SCENE.set(page::scene_from_hash(&clock::hash()));
    wasm_bindgen_futures::spawn_local(async {
        if let Err(e) = run().await {
            dom::set_text("err", &e);
        }
    });
}

/// Show another scene (`triangle` or `cube`), from the page's buttons.
#[wasm_bindgen]
pub fn set_scene(name: &str) -> Result<(), JsValue> {
    let scene: Scene = name.parse().map_err(|e: String| JsValue::from_str(&e))?;
    SCENE.set(scene);
    Ok(())
}

async fn run() -> Result<(), String> {
    if !dom::has_webgpu() {
        return Err(page::NO_WEBGPU.to_string());
    }
    let canvas = dom::canvas()?;
    let size = dom::fit(&canvas);
    let target = wgpu::SurfaceTarget::Canvas(canvas.clone());
    let (gpu, surface) = Gpu::with_surface(Backend::WebGpu, None, target)
        .await
        .map_err(|e| e.to_string())?;
    let surface =
        WindowSurface::new(&gpu, surface, size.0, size.1, true).map_err(|e| e.to_string())?;
    let renderer = Renderer::new(&gpu, surface.format());
    let live = Live {
        gpu,
        surface,
        renderer,
        canvas,
        size,
        clock: FrameClock::new(Instant::now()),
    };
    animate(live);
    Ok(())
}

/// Draw a frame on every repaint until something fails.
fn animate(mut live: Live) {
    let slot: Slot = Rc::new(RefCell::new(None));
    let again = slot.clone();
    *slot.borrow_mut() = Some(Closure::new(move || match draw(&mut live) {
        Ok(()) => {
            if let Some(f) = again.borrow().as_ref() {
                clock::next_frame(f);
            }
        }
        Err(e) => dom::set_text("err", &e),
    }));
    if let Some(f) = slot.borrow().as_ref() {
        clock::next_frame(f);
    }
}

fn draw(live: &mut Live) -> Result<(), String> {
    let size = dom::fit(&live.canvas);
    if size != live.size {
        live.surface.resize(&live.gpu, size.0, size.1);
        live.size = size;
    }
    let scene = SCENE.get();
    let elapsed = live.clock.elapsed(Instant::now());
    let params = SceneParams {
        angle_deg: elapsed.as_secs_f32() * DEGREES_PER_SECOND,
        camera: scene.start().unwrap_or_default(),
        ..Default::default()
    };
    let frame = match live.surface.frame(&live.gpu) {
        Frame::Ready(frame) => frame,
        Frame::Skip | Frame::Hidden => return Ok(()),
        Frame::Lost => return Err("the canvas's GPU surface was lost: reload the page".into()),
    };
    let target = (frame, live.surface.depth());
    let (counters, _) = live
        .renderer
        .present(&live.gpu, (scene, params), target, false)
        .map_err(|e| e.to_string())?;
    let name = live.gpu.adapter_name();
    dom::set_text("banner", &page::banner(scene, &name, live.surface.format()));
    if let Some(second) = live.clock.tick(Instant::now(), counters) {
        dom::set_text("stat", &second.to_string());
    }
    Ok(())
}
