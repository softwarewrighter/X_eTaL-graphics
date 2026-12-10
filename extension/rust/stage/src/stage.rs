//! Sets of point lights (a frame lists one, shaded by clustered forward
//! shading) with the sun's strength, skies, and sprays of particles
//! moved to a time: each made from Floats, named by an id.

use xetal_ext_graphics_state::{floats, id, with};
use xetal_ext_sdk::{OwnedError, Value};

/// One Float: the second argument of a function taking an id and a
/// number.
fn number(v: &Value, what: &str) -> Result<f64, OwnedError> {
    match floats(v)?[..] {
        [x] => Ok(x),
        ref xs => Err(OwnedError::invalid_argument(format!(
            "{what} takes one number, got {}",
            xs.len()
        ))),
    }
}

pub fn lights(args: &[Value]) -> Result<Value, OwnedError> {
    let rows = floats(&args[0])?;
    with(|g| g.staging().lights(&rows)).map(Value::Int)
}

pub fn relight(args: &[Value]) -> Result<Value, OwnedError> {
    let (set, rows) = (id(&args[0])?, floats(&args[1])?);
    with(|g| g.staging().lights_set(set, &rows)).map(Value::Int)
}

pub fn sun(args: &[Value]) -> Result<Value, OwnedError> {
    let (set, strength) = (id(&args[0])?, number(&args[1], "sun")?);
    with(|g| g.staging().sun(set, strength)).map(Value::Int)
}

pub fn sky(args: &[Value]) -> Result<Value, OwnedError> {
    let colors = floats(&args[0])?;
    with(|g| g.staging().sky(&colors)).map(Value::Int)
}

pub fn spray(args: &[Value]) -> Result<Value, OwnedError> {
    let row = floats(&args[0])?;
    with(|g| g.staging().spray(&row)).map(Value::Int)
}

pub fn at(args: &[Value]) -> Result<Value, OwnedError> {
    let (spray, seconds) = (id(&args[0])?, number(&args[1], "at")?);
    with(|g| g.staging().spray_at(spray, seconds)).map(Value::Int)
}
