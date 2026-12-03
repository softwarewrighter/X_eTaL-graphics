//! Cameras, drawing a frame, saving it.

use std::path::Path;

use graphics_image::save_png;
use xetal_ext_sdk::{OwnedError, Value, number, text};

use crate::state::{floats, id, ints, with};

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
    with(|g| {
        g.scene_render(target, camera, &items)?;
        Ok(Value::Int(g.metrics().draw_calls as i64))
    })
}

pub(crate) fn save(args: &[Value]) -> Result<Value, OwnedError> {
    let (target, path) = (id(&args[0])?, text(&args[1])?);
    let img = with(|g| g.target_read(target))?;
    save_png(&img, Path::new(&path)).map_err(OwnedError::failure)?;
    Ok(Value::Int(1))
}
