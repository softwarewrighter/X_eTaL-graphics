//! Cameras, drawing a frame, saving it.

use std::path::Path;

use graphics_image::save_png;
use xetal_ext_sdk::{OwnedError, Value, number, text};
use xetal_ext_ui::{frame_wanted, frames_dir};

use crate::state::{floats, id, ints, with};
use crate::window::before_frame;

pub(crate) fn camera(_: &[Value]) -> Result<Value, OwnedError> {
    with(|g| g.camera_create()).map(Value::Int)
}

pub(crate) fn orbit(args: &[Value]) -> Result<Value, OwnedError> {
    let (camera, degrees) = (id(&args[0])?, number(&args[1])?);
    with(|g| g.camera_orbit(camera, degrees))?;
    Ok(Value::Int(camera))
}

pub(crate) fn eye(args: &[Value]) -> Result<Value, OwnedError> {
    let (camera, eye) = (id(&args[0])?, floats(&args[1])?);
    with(|g| g.camera_first_person(camera, &eye))?;
    Ok(Value::Int(camera))
}

pub(crate) fn fog(args: &[Value]) -> Result<Value, OwnedError> {
    let (camera, density) = (id(&args[0])?, number(&args[1])?);
    with(|g| g.camera_fog(camera, density))?;
    Ok(Value::Int(camera))
}

pub(crate) fn render(args: &[Value]) -> Result<Value, OwnedError> {
    let (_, pair) = ints(&args[0], "a graphics id")?;
    let &[target, camera] = pair.as_slice() else {
        return Err(OwnedError::invalid_argument(
            "render takes (target camera) on the left; camera 0 is none",
        ));
    };
    let (_, items) = ints(&args[1], "a graphics id")?;
    let frame = before_frame(target)?;
    let calls = with(|g| {
        g.scene_render(target, camera, &items)?;
        Ok(g.metrics().draw_calls as i64)
    })?;
    if let Some((window, n)) = frame {
        saved(target, window, n)?;
    }
    Ok(Value::Int(calls))
}

/// With XETAL_FRAMES=DIR, a window's frame n saved as
/// DIR/graphics-WINDOW-N.png (only those in XETAL_FRAMES_ONLY, if set).
fn saved(target: i64, window: usize, n: u64) -> Result<(), OwnedError> {
    let Some(dir) = frames_dir().filter(|_| frame_wanted(n)) else {
        return Ok(());
    };
    let img = with(|g| g.target_read(target))?;
    let path = dir.join(format!("graphics-{window}-{n}.png"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| OwnedError::failure(e.to_string()))?;
    }
    save_png(&img, &path).map_err(OwnedError::failure)
}

pub(crate) fn save(args: &[Value]) -> Result<Value, OwnedError> {
    let (target, path) = (id(&args[0])?, text(&args[1])?);
    let img = with(|g| g.target_read(target))?;
    save_png(&img, Path::new(&path)).map_err(OwnedError::failure)?;
    Ok(Value::Int(1))
}
