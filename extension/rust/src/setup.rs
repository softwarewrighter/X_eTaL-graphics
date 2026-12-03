//! Opening the GPU, what it can do, what drawing cost, releasing.

use graphics_ops::Graphics;
use xetal_ext_sdk::{Array, ArrayData, OwnedError, Value, text};

use crate::state::{id, install, with};

pub(crate) fn open(args: &[Value]) -> Result<Value, OwnedError> {
    let graphics =
        Graphics::open(&text(&args[0])?).map_err(|e| OwnedError::failure(e.to_string()))?;
    let backend = graphics.backend();
    install(graphics);
    Ok(Value::Text(backend.into()))
}

pub(crate) fn capabilities(_: &[Value]) -> Result<Value, OwnedError> {
    with(|g| Ok(Value::Text(g.capabilities().join(" "))))
}

pub(crate) fn metrics(_: &[Value]) -> Result<Value, OwnedError> {
    let m = with(|g| Ok(g.metrics()))?;
    let counts = [m.frames, m.draw_calls, m.bytes_uploaded, m.live].map(|n| n as i64);
    let array = Array::vector(ArrayData::Int(counts.to_vec()))
        .map_err(|e| OwnedError::failure(e.to_string()))?;
    Ok(Value::Array(array))
}

pub(crate) fn release(args: &[Value]) -> Result<Value, OwnedError> {
    let id = id(&args[0])?;
    with(|g| g.release(id))?;
    crate::window::close(id)?;
    Ok(Value::Int(1))
}
