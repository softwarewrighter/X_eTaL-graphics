//! Walking through the walk scene: keys held (WASD or arrows to move,
//! Space and Shift to rise and sink), the mouse to look while the
//! cursor is grabbed (click the window to grab, Escape to release).

use graphics_math::{FirstPerson, Walk};
use winit::event::{ElementState, KeyEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window};

use crate::app::App;

/// Walking speed in meters a second.
const SPEED: f32 = 4.0;
/// Degrees turned per pixel of mouse movement.
const DEGREES_PER_PIXEL: f32 = 0.12;
/// The longest step a frame may take, so a stall does not teleport.
const MAX_STEP_SECONDS: f32 = 0.1;

/// The keys held and the mouse movement not yet applied.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Controls {
    /// forward, back, left, right, up, down
    held: [bool; 6],
    look: (f32, f32),
    pub(crate) grabbed: bool,
}

impl Controls {
    /// Note a movement key going down or up; false for other keys.
    pub(crate) fn key(&mut self, code: KeyCode, pressed: bool) -> bool {
        let slot = match code {
            KeyCode::KeyW | KeyCode::ArrowUp => 0,
            KeyCode::KeyS | KeyCode::ArrowDown => 1,
            KeyCode::KeyA | KeyCode::ArrowLeft => 2,
            KeyCode::KeyD | KeyCode::ArrowRight => 3,
            KeyCode::Space => 4,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => 5,
            _ => return false,
        };
        self.held[slot] = pressed;
        true
    }

    /// Mouse movement in pixels (right and down positive), kept for
    /// the next frame while the cursor is grabbed.
    pub(crate) fn mouse(&mut self, dx: f64, dy: f64) {
        if self.grabbed {
            self.look.0 += dx as f32;
            self.look.1 += dy as f32;
        }
    }

    /// Which way the held keys say to walk.
    pub(crate) fn direction(&self) -> Walk {
        let axis = |plus: usize, minus: usize| {
            f32::from(u8::from(self.held[plus])) - f32::from(u8::from(self.held[minus]))
        };
        Walk {
            forward: axis(0, 1),
            right: axis(3, 2),
            up: axis(4, 5),
        }
    }

    /// Turn `camera` by the mouse movement since the last frame (moving
    /// the mouse down looks down) and walk it for `seconds`.
    pub(crate) fn apply(&mut self, camera: &mut FirstPerson, seconds: f32) {
        let (dx, dy) = std::mem::take(&mut self.look);
        camera.look(dx * DEGREES_PER_PIXEL, -dy * DEGREES_PER_PIXEL);
        camera.walk(
            self.direction(),
            SPEED * seconds.clamp(0.0, MAX_STEP_SECONDS),
        );
    }
}

impl App {
    /// A key in a first-person scene: movement keys held or released.
    pub(crate) fn walk_key(&mut self, event: &KeyEvent) {
        let first_person = self.options.scene.start().is_some();
        if let (true, PhysicalKey::Code(code)) = (first_person, event.physical_key) {
            self.controls
                .key(code, event.state == ElementState::Pressed);
        }
    }

    /// Escape: release a grabbed cursor first, quit otherwise.
    pub(crate) fn escape(&mut self, event_loop: &ActiveEventLoop) {
        if self.controls.grabbed {
            self.grab(false);
        } else {
            event_loop.exit();
        }
    }

    /// Grab (hide and lock) or release the cursor, in first-person
    /// scenes only; releasing also lets go of every key.
    pub(crate) fn grab(&mut self, on: bool) {
        let Some(s) = &self.state else { return };
        if self.options.scene.start().is_none() || self.controls.grabbed == on {
            return;
        }
        let window: &Window = &s.window;
        let grabbed = match on {
            // lock the cursor, or confine it where locking is not offered
            true => window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined)),
            false => window.set_cursor_grab(CursorGrabMode::None).map(|_| ()),
        };
        if let (true, Err(e)) = (on, &grabbed) {
            println!("cannot grab the cursor ({e}): mouse look is off");
        }
        self.controls = Controls {
            grabbed: on && grabbed.is_ok(),
            ..Controls::default()
        };
        window.set_cursor_visible(!self.controls.grabbed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graphics_math::FirstPerson;

    #[test]
    fn wasd_and_arrows_walk_and_opposite_keys_cancel() {
        let mut c = Controls::default();
        assert!(c.key(KeyCode::KeyW, true));
        assert!(c.key(KeyCode::ArrowRight, true));
        assert!(!c.key(KeyCode::KeyQ, true), "not a movement key");
        let w = c.direction();
        assert_eq!((w.forward, w.right, w.up), (1.0, 1.0, 0.0));
        c.key(KeyCode::ArrowDown, true);
        c.key(KeyCode::Space, true);
        let w = c.direction();
        assert_eq!((w.forward, w.right, w.up), (0.0, 1.0, 1.0));
        c.key(KeyCode::KeyW, false);
        assert_eq!(c.direction().forward, -1.0);
    }

    #[test]
    fn the_mouse_looks_only_while_grabbed_and_down_looks_down() {
        let mut camera = FirstPerson::default();
        let mut c = Controls::default();
        c.mouse(100.0, 0.0);
        c.apply(&mut camera, 0.0);
        assert_eq!(camera, FirstPerson::default(), "not grabbed");
        c.grabbed = true;
        c.mouse(50.0, 25.0);
        c.mouse(50.0, 25.0);
        c.apply(&mut camera, 0.0);
        assert!((camera.yaw_deg - 100.0 * DEGREES_PER_PIXEL).abs() < 1e-4);
        assert!((camera.pitch_deg + 50.0 * DEGREES_PER_PIXEL).abs() < 1e-4);
        let before = camera;
        c.apply(&mut camera, 0.0);
        assert_eq!(camera, before, "movement is applied once");
    }

    #[test]
    fn walking_goes_at_the_speed_and_a_stalled_frame_is_capped() {
        let mut c = Controls::default();
        c.key(KeyCode::KeyW, true);
        let mut camera = FirstPerson::default();
        c.apply(&mut camera, 0.05);
        let moved = FirstPerson::default().position.z - camera.position.z;
        assert!((moved - SPEED * 0.05).abs() < 1e-4, "{moved}");
        let mut camera = FirstPerson::default();
        c.apply(&mut camera, 3.0);
        let moved = FirstPerson::default().position.z - camera.position.z;
        assert!((moved - SPEED * MAX_STEP_SECONDS).abs() < 1e-4, "{moved}");
    }
}
