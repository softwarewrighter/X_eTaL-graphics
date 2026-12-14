//! Targets shown in windows. A window's target is an ordinary
//! offscreen target (the scenes draw into the format their goldens
//! pin); each frame rendered into it is then copied onto the window's
//! surface (Blit) and presented. The window itself belongs to the host
//! (winit, on the main thread); only its surface is handed in here.

use graphics_scenes::Blit;
use graphics_wgpu::{Frame, WindowSurface};

use crate::Graphics;
use crate::graphics::text;
use crate::render::Target;

/// A target's window: its configured surface and the copy onto it.
pub(crate) struct Window {
    surface: WindowSurface,
    blit: Blit,
}

impl Graphics {
    /// The GPU's instance, which makes a window's surface (where the
    /// window lives: the main thread).
    pub fn instance(&self) -> wgpu::Instance {
        self.gpu.instance().clone()
    }

    /// Show `target`'s frames in the window `surface` belongs to, its
    /// inner size `width` by `height` pixels; `vsync` paces presenting
    /// to the display.
    pub fn window_attach(
        &mut self,
        target: i64,
        surface: wgpu::Surface<'static>,
        (width, height): (u32, u32),
        vsync: bool,
    ) -> Result<(), String> {
        let gpu = &self.gpu;
        let t = self.targets.get_mut(target).map_err(text)?;
        let surface = WindowSurface::new(gpu, surface, width, height, vsync).map_err(text)?;
        let blit = Blit::new(&gpu.device, surface.format());
        t.window = Some(Window { surface, blit });
        Ok(())
    }

    /// The window of `target` is now `width` by `height` pixels: the
    /// surface follows, and the target is drawn at that size from the
    /// next frame (a zero size, minimized, keeps the old target).
    pub fn window_resize(
        &mut self,
        target: i64,
        (width, height): (u32, u32),
    ) -> Result<(), String> {
        let t = self.targets.get_mut(target).map_err(text)?;
        let Some(mut window) = t.window.take() else {
            return Err(format!("target {target} has no window"));
        };
        window.surface.resize(&self.gpu, width, height);
        if width > 0 && height > 0 {
            let settings = t.settings;
            let size = (i64::from(width), i64::from(height));
            *t = Target::new((&self.gpu, &self.stage.post), size)?;
            t.settings = settings;
        }
        t.window = Some(window);
        Ok(())
    }

    /// Copy `target`'s new frame onto its window, if it has one. A
    /// window that cannot be seen, or whose surface was just
    /// reconfigured, skips the frame.
    pub(crate) fn show(&mut self, target: i64) -> Result<(), String> {
        let gpu = &self.gpu;
        let t = self.targets.get_mut(target).map_err(text)?;
        let Some(window) = t.window.as_mut() else {
            return Ok(());
        };
        let texture = match window.surface.frame(gpu) {
            Frame::Ready(texture) => texture,
            Frame::Skip | Frame::Hidden => return Ok(()),
            Frame::Lost => return Err("the window's surface was lost".into()),
        };
        let view = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(window.surface.format()),
            ..Default::default()
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        window
            .blit
            .record(&gpu.device, &mut encoder, &t.view, &view);
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(texture);
        Ok(())
    }
}
