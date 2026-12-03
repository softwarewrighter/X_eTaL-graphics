//! Making resources from X_eTaL's arrays.

use xetal_ext_sdk::{OwnedError, Value};

use crate::state::{floats, id, ints, with};

pub(crate) fn target(args: &[Value]) -> Result<Value, OwnedError> {
    let (_, size) = ints(&args[0], "a size in pixels")?;
    let &[width, height] = size.as_slice() else {
        return Err(OwnedError::invalid_argument("target takes width height"));
    };
    with(|g| g.target_create(width, height)).map(Value::Int)
}

pub(crate) fn flat(args: &[Value]) -> Result<Value, OwnedError> {
    let vertices = floats(&args[0])?;
    with(|g| g.flat_create(&vertices)).map(Value::Int)
}

pub(crate) fn mesh(args: &[Value]) -> Result<Value, OwnedError> {
    let vertices = floats(&args[0])?;
    let (_, indices) = ints(&args[1], "a vertex index")?;
    with(|g| g.mesh_create(&vertices, &indices)).map(Value::Int)
}

pub(crate) fn grid(args: &[Value]) -> Result<Value, OwnedError> {
    let (shape, codes) = ints(&args[1], "a cell code")?;
    let &[depth, width] = shape.as_slice() else {
        return Err(OwnedError::invalid_argument(format!(
            "grid codes: a depth by width matrix, not a rank {} array",
            shape.len()
        )));
    };
    let mut light = floats(&args[0])?;
    if light.len() == 1 {
        light = vec![light[0]; codes.len()];
    }
    with(|g| g.grid_create(width as i64, depth as i64, &codes, &light)).map(Value::Int)
}

pub(crate) fn sprites(args: &[Value]) -> Result<Value, OwnedError> {
    let places = floats(&args[0])?;
    with(|g| g.sprites_create(&places)).map(Value::Int)
}

pub(crate) fn sprites_set(args: &[Value]) -> Result<Value, OwnedError> {
    let id = id(&args[0])?;
    let places = floats(&args[1])?;
    with(|g| g.sprites_set(id, &places))?;
    Ok(Value::Int(id))
}
