//! Sets of instances: a lit mesh drawn at many places in one draw, a
//! row each (n by 8: x y z, yaw, scale, red green blue; or n by 13
//! with a full transform: x y z, a quaternion, three scales, red green
//! blue), rewritten in
//! place and in part; the light a lit mesh, a grid or a set gives off,
//! and its material.

use xetal_ext_sdk::{OwnedError, Value};

use crate::state::{floats, id, ints, with};

pub(crate) fn instances(args: &[Value]) -> Result<Value, OwnedError> {
    let mesh = id(&args[0])?;
    let rows = floats(&args[1])?;
    with(|g| g.instances_create(mesh, &rows)).map(Value::Int)
}

pub(crate) fn transforms(args: &[Value]) -> Result<Value, OwnedError> {
    let mesh = id(&args[0])?;
    let rows = floats(&args[1])?;
    with(|g| g.transforms_create(mesh, &rows)).map(Value::Int)
}

pub(crate) fn instances_set(args: &[Value]) -> Result<Value, OwnedError> {
    let (_, at) = ints(&args[0], "a graphics id or a row")?;
    let &[set, first] = at.as_slice() else {
        return Err(OwnedError::invalid_argument(
            "instances_set takes (set first) on the left",
        ));
    };
    let rows = floats(&args[1])?;
    with(|g| g.instances_set(set, first, &rows))?;
    Ok(Value::Int(set))
}

pub(crate) fn glow(args: &[Value]) -> Result<Value, OwnedError> {
    let lit = id(&args[0])?;
    let rgb = floats(&args[1])?;
    with(|g| g.glow_set(lit, &rgb))?;
    Ok(Value::Int(lit))
}

pub(crate) fn material(args: &[Value]) -> Result<Value, OwnedError> {
    let lit = id(&args[0])?;
    let values = floats(&args[1])?;
    with(|g| g.material_set(lit, &values))?;
    Ok(Value::Int(lit))
}
