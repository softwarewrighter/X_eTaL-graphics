//! The instancing scene's and the rooms' keys.

use graphics_scene::{FieldParams, RoomsParams};

/// Which of keys 1 to 4 `code` is.
fn digit(code: &str) -> Option<usize> {
    ["Digit1", "Digit2", "Digit3", "Digit4"]
        .iter()
        .position(|d| *d == code)
}

/// The instancing scene's keys: 1 to 4 the cubes, m the rows sent; what
/// changed, or None for other keys.
pub(crate) fn field_key(field: &mut FieldParams, code: &str) -> Option<String> {
    if code == "KeyM" {
        field.tenth = field.tenth.xor(Some(0));
        let says = match field.tenth {
            Some(_) => "sending a tenth of the rows a frame",
            None => "sending every row a frame",
        };
        return Some(says.to_string());
    }
    field.count = FieldParams::COUNTS[digit(code)?];
    Some(format!("{} cubes", field.count))
}

/// The rooms' keys: 1 to 4 the moving lights, h shadows, f finishing;
/// what changed, or None for other keys.
pub(crate) fn rooms_key(rooms: &mut RoomsParams, code: &str) -> Option<String> {
    let says = match code {
        "KeyH" => {
            rooms.shadows = !rooms.shadows;
            ["shadows off", "shadows on"][usize::from(rooms.shadows)]
        }
        "KeyF" => {
            rooms.finished = !rooms.finished;
            ["unfinished", "finished"][usize::from(rooms.finished)]
        }
        _ => {
            rooms.lights = RoomsParams::LIGHTS[digit(code)?];
            return Some(format!("{} moving lights", rooms.lights));
        }
    };
    Some(says.to_string())
}
