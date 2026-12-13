//! Sets of point lights (a frame lists one, shaded by clustered forward
//! shading) with the sun's strength and what casts shadows: each made
//! from Floats, named by an id.

use xetal_ext_graphics_state::{floats, id, with};
use xetal_ext_sdk::{OwnedError, Value};

use crate::args::number;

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

pub fn shadows(args: &[Value]) -> Result<Value, OwnedError> {
    let (set, row) = (id(&args[0])?, floats(&args[1])?);
    with(|g| g.staging().shadows(set, &row)).map(Value::Int)
}
