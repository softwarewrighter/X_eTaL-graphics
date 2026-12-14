//! The rooms scene's keys: 1 to 4 pick 16, 64, 256 or 1,024 moving
//! lights (the braziers' are always there); h turns shadows off and on,
//! f the finishing (bloom, ambient occlusion, tonemapping).

use graphics_wgpu::{RoomsParams, Scene};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::app::App;

/// The light counts keys 1 to 4 pick.
pub(crate) const LIGHTS: [usize; 4] = [16, 64, 256, 1024];

/// The rooms after `code` is pressed, and what changed; None for keys
/// the rooms do not use.
pub(crate) fn rooms_key(r: RoomsParams, code: KeyCode) -> Option<(RoomsParams, String)> {
    if code == KeyCode::KeyH {
        let shadows = !r.shadows;
        let says = if shadows { "shadows on" } else { "shadows off" };
        return Some((RoomsParams { shadows, ..r }, says.to_string()));
    }
    if code == KeyCode::KeyF {
        let finished = !r.finished;
        let says = if finished { "finished" } else { "unfinished" };
        return Some((RoomsParams { finished, ..r }, says.to_string()));
    }
    let k = match code {
        KeyCode::Digit1 => 0,
        KeyCode::Digit2 => 1,
        KeyCode::Digit3 => 2,
        KeyCode::Digit4 => 3,
        _ => return None,
    };
    let lights = LIGHTS[k];
    Some((
        RoomsParams { lights, ..r },
        format!("{lights} moving lights"),
    ))
}

impl App {
    /// A key in the rooms scene: the number of moving lights.
    pub(crate) fn rooms_key(&mut self, event: &KeyEvent) {
        let pressed = event.state == ElementState::Pressed && !event.repeat;
        if let (Scene::Rooms, true, PhysicalKey::Code(code)) =
            (self.options.scene, pressed, event.physical_key)
            && let Some((rooms, says)) = rooms_key(self.rooms, code)
        {
            self.rooms = rooms;
            println!("{says}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_pick_the_moving_lights() {
        let r = RoomsParams::default();
        let (r, says) = rooms_key(r, KeyCode::Digit4).unwrap();
        assert_eq!((r.lights, says.as_str()), (1024, "1024 moving lights"));
        assert!(rooms_key(r, KeyCode::KeyM).is_none());
        let (r, says) = rooms_key(r, KeyCode::KeyH).unwrap();
        assert_eq!((r.shadows, says.as_str()), (false, "shadows off"));
        let (r, says) = rooms_key(r, KeyCode::KeyF).unwrap();
        assert_eq!((r.finished, says.as_str()), (false, "unfinished"));
    }
}
