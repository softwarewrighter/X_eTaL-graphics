//! Skies, and sprays of particles moved to a time: each made from
//! Floats, named by an id.

use xetal_ext_graphics_state::{floats, id, with};

use crate::args::number;
use xetal_ext_sdk::{OwnedError, Value};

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

pub fn post(args: &[Value]) -> Result<Value, OwnedError> {
    let (target, row) = (id(&args[0])?, floats(&args[1])?);
    with(|g| g.target_post(target, &row)).map(Value::Int)
}
