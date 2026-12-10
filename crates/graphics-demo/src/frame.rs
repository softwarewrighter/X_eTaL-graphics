//! Drawing one frame: the surface's next texture, the scene, the
//! optional capture, the clock; pausing while the window is hidden.

use std::path::PathBuf;
use web_time::Instant;

use graphics_core::Error;
use graphics_image::save_png;
use graphics_wgpu::{Frame, RoomsParams, SceneParams};
use winit::event::{ElementState, KeyEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};

use crate::app::{App, CAPTURE_AFTER, DEGREES_PER_SECOND, HIDDEN_RETRY};
use crate::field::field_at;

/// How close the camera may come to a wall, in meters.
const BODY_RADIUS: f32 = 0.3;

impl App {
    pub(crate) fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let elapsed = self.clock.elapsed(Instant::now());
        let capture = self.options.capture.is_some() && elapsed >= CAPTURE_AFTER;
        let now = Instant::now();
        let step = self
            .last_frame
            .replace(now)
            .map(|t| (now - t).as_secs_f32());
        let before = self.camera.position;
        self.controls.apply(&mut self.camera, step.unwrap_or(0.0));
        if let Some(level) = &self.level {
            let moved = self.camera.position - before;
            self.camera.position = level.slide(before, moved, BODY_RADIUS);
        }
        let params = SceneParams {
            angle_deg: elapsed.as_secs_f32() * DEGREES_PER_SECOND,
            camera: self.camera,
            filter: self.options.filter,
            field: field_at(self.field, self.frames, elapsed.as_secs_f64()),
            rooms: RoomsParams {
                time: elapsed.as_secs_f64(),
                ..self.rooms
            },
        };
        self.frames += 1;
        let Some(s) = &mut self.state else { return };
        let frame = s.surface.frame(&s.gpu);
        pause(&mut self.paused_until, matches!(frame, Frame::Hidden));
        let frame = match frame {
            Frame::Ready(frame) => frame,
            Frame::Skip | Frame::Hidden => return,
            Frame::Lost => {
                if let Err(e) = s.surface.recreate(&s.gpu, s.window.clone()) {
                    self.fail(event_loop, e);
                }
                return;
            }
        };
        let scene = (self.options.scene, params);
        let drawn = s
            .renderer
            .present(&s.gpu, scene, (frame, s.surface.depth()), capture);
        let counters = match drawn.and_then(|(counters, image)| {
            self.save_capture(image)?;
            Ok(counters)
        }) {
            Ok(counters) => counters,
            Err(e) => return self.fail(event_loop, e),
        };
        if let Some(second) = self.clock.tick(Instant::now(), counters) {
            println!("{second}");
        }
    }

    /// Save a captured frame (once) to the `--capture` path.
    fn save_capture(&mut self, image: Option<graphics_image::Rgba8>) -> Result<(), Error> {
        let Some((image, path)) = with_capture_path(image, &mut self.options.capture) else {
            return Ok(());
        };
        save_png(&image, &path).map_err(Error::Gpu)?;
        println!(
            "captured {} ({}, the presented frame)",
            path.display(),
            image.size
        );
        Ok(())
    }

    pub(crate) fn fail(&mut self, event_loop: &ActiveEventLoop, e: Error) {
        self.error = Some(e);
        event_loop.exit();
    }
}

/// Pause drawing while hidden, saying so once when it starts and ends.
fn pause(paused_until: &mut Option<Instant>, hidden: bool) {
    match (hidden, paused_until.is_some()) {
        (true, false) => {
            println!("window hidden (minimized, covered or screen locked): drawing paused")
        }
        (false, true) => println!("window visible: drawing resumed"),
        _ => {}
    }
    *paused_until = hidden.then(|| Instant::now() + HIDDEN_RETRY);
}

/// The image and where to save it, taking the path only when there is
/// an image: frames before the capture have none and must leave the
/// path for the one that does.
fn with_capture_path<T>(image: Option<T>, path: &mut Option<PathBuf>) -> Option<(T, PathBuf)> {
    let image = image?;
    Some((image, path.take()?))
}

pub(crate) fn is_escape(event: &KeyEvent) -> bool {
    event.state == ElementState::Pressed && event.logical_key == Key::Named(NamedKey::Escape)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_without_an_image_keep_the_capture_path() {
        let mut path = Some(PathBuf::from("out.png"));
        assert_eq!(with_capture_path(None::<u8>, &mut path), None);
        assert!(path.is_some(), "a frame with no image took the path");
        let got = with_capture_path(Some(7u8), &mut path);
        assert_eq!(got, Some((7, PathBuf::from("out.png"))));
        assert_eq!(
            with_capture_path(Some(8u8), &mut path),
            None,
            "captured twice"
        );
    }
}
