//! The instancing scene's keys and motion: 1 to 4 pick 100, 1,000,
//! 10,000 or 100,000 cubes; m switches between sending every row a
//! frame and a tenth of them (a different tenth each frame).

use graphics_wgpu::{FieldParams, Scene};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::app::App;

/// The counts keys 1 to 4 pick.
pub(crate) const COUNTS: [usize; 4] = [100, 1000, 10_000, 100_000];

/// The field after `code` is pressed, and what changed; None for keys
/// the field does not use.
pub(crate) fn field_key(f: FieldParams, code: KeyCode) -> Option<(FieldParams, String)> {
    let pick = |n: usize| (FieldParams { count: n, ..f }, format!("{n} cubes"));
    match code {
        KeyCode::Digit1 => Some(pick(COUNTS[0])),
        KeyCode::Digit2 => Some(pick(COUNTS[1])),
        KeyCode::Digit3 => Some(pick(COUNTS[2])),
        KeyCode::Digit4 => Some(pick(COUNTS[3])),
        KeyCode::KeyM => {
            let tenth = f.tenth.xor(Some(0));
            let says = match tenth {
                Some(_) => "sending a tenth of the rows a frame",
                None => "sending every row a frame",
            };
            Some((FieldParams { tenth, ..f }, says.to_string()))
        }
        _ => None,
    }
}

/// The field at frame `frame`, `seconds` in: a tenth mode sends the
/// frame's tenth.
pub(crate) fn field_at(f: FieldParams, frame: u64, seconds: f64) -> FieldParams {
    FieldParams {
        time: seconds,
        tenth: f.tenth.map(|_| (frame % 10) as usize),
        ..f
    }
}

impl App {
    /// A key in the instancing scene: the count or the mode.
    pub(crate) fn field_key(&mut self, event: &KeyEvent) {
        let pressed = event.state == ElementState::Pressed && !event.repeat;
        if let (Scene::Instancing, true, PhysicalKey::Code(code)) =
            (self.options.scene, pressed, event.physical_key)
            && let Some((field, says)) = field_key(self.field, code)
        {
            self.field = field;
            println!("{says}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_pick_the_count_and_m_switches_the_mode() {
        let f = FieldParams::default();
        let (f, says) = field_key(f, KeyCode::Digit3).unwrap();
        assert_eq!((f.count, says.as_str()), (10_000, "10000 cubes"));
        let (f, says) = field_key(f, KeyCode::KeyM).unwrap();
        assert_eq!(f.tenth, Some(0));
        assert_eq!(says, "sending a tenth of the rows a frame");
        let (f, _) = field_key(f, KeyCode::KeyM).unwrap();
        assert_eq!(f.tenth, None);
        assert!(field_key(f, KeyCode::KeyQ).is_none());
    }

    #[test]
    fn a_tenth_mode_sends_the_frames_tenth() {
        let f = FieldParams {
            tenth: Some(0),
            ..FieldParams::default()
        };
        assert_eq!(field_at(f, 23, 1.5).tenth, Some(3));
        assert_eq!(field_at(f, 23, 1.5).time, 1.5);
        assert_eq!(field_at(FieldParams::default(), 23, 1.5).tenth, None);
    }
}
