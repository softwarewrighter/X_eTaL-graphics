//! Walking and looking: the movement keys held and the mouse movement
//! not yet applied, while the mouse is grabbed.

use graphics_math::{FirstPerson, Walk};

/// Walking speed in meters a second.
const SPEED: f32 = 4.0;
/// Degrees turned per pixel of mouse movement.
const DEGREES_PER_PIXEL: f32 = 0.12;
/// The longest step a frame may take, so a stall does not teleport.
const MAX_STEP_SECONDS: f32 = 0.1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// forward, back, left, right, up, down
    held: [bool; 6],
    moved: (f32, f32),
    grabbed: bool,
}

impl Look {
    /// Note a movement key (`code`) going down or up; false for others.
    pub fn key(&mut self, code: &str, pressed: bool) -> bool {
        let slot = match code {
            "KeyW" | "ArrowUp" => 0,
            "KeyS" | "ArrowDown" => 1,
            "KeyA" | "ArrowLeft" => 2,
            "KeyD" | "ArrowRight" => 3,
            "Space" => 4,
            "ShiftLeft" | "ShiftRight" => 5,
            _ => return false,
        };
        self.held[slot] = pressed;
        true
    }

    /// Grab or release the mouse; releasing lets go of every key.
    pub fn grab(&mut self, on: bool) {
        self.grabbed = on;
        if !on {
            *self = Look::default();
        }
    }

    pub fn grabbed(&self) -> bool {
        self.grabbed
    }

    /// Mouse movement in pixels (right and down positive), kept for the
    /// next frame while the mouse is grabbed.
    pub fn mouse(&mut self, dx: f64, dy: f64) {
        if self.grabbed {
            self.moved.0 += dx as f32;
            self.moved.1 += dy as f32;
        }
    }

    /// Mouse movement while a button is held (dragging to look, where
    /// the mouse is not grabbed), kept for the next frame.
    pub fn drag(&mut self, dx: f64, dy: f64) {
        self.moved.0 += dx as f32;
        self.moved.1 += dy as f32;
    }

    /// Turn `camera` by the mouse movement since the last frame (moving
    /// the mouse down looks down) and walk it for `seconds`.
    pub fn apply(&mut self, camera: &mut FirstPerson, seconds: f32) {
        let (dx, dy) = std::mem::take(&mut self.moved);
        camera.look(dx * DEGREES_PER_PIXEL, -dy * DEGREES_PER_PIXEL);
        let held = |plus: usize, minus: usize| {
            f32::from(u8::from(self.held[plus])) - f32::from(u8::from(self.held[minus]))
        };
        let walk = Walk {
            forward: held(0, 1),
            right: held(3, 2),
            up: held(4, 5),
        };
        camera.walk(walk, SPEED * seconds.clamp(0.0, MAX_STEP_SECONDS));
    }
}
