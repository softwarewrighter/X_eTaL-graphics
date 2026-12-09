//! Sets of instances: a lit mesh drawn at many places in one draw, a
//! row each (n by 8: x y z, yaw, scale, red green blue; or n by 13
//! with a full transform: x y z, a quaternion, three scales, red green
//! blue), rewritten in
//! place and in part; node trees, posed a frame at a time; the light a
//! lit mesh, a grid or a set gives off.

use xetal_ext_sdk::{OwnedError, Value};

use graphics_ops::split_rows;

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

pub(crate) fn tree(args: &[Value]) -> Result<Value, OwnedError> {
    let (_, nodes) = ints(&args[0], "a mesh id or a parent")?;
    if nodes.is_empty() || nodes.len() % 2 != 0 {
        return Err(OwnedError::invalid_argument(format!(
            "tree takes an n by 2 matrix on the left (mesh id or 0, parent from 1 or 0), got {} numbers",
            nodes.len()
        )));
    }
    let meshes: Vec<i64> = nodes.iter().step_by(2).copied().collect();
    let parents: Vec<i64> = nodes.iter().skip(1).step_by(2).copied().collect();
    let (rest, joints) =
        split_rows(meshes.len(), &floats(&args[1])?).map_err(OwnedError::invalid_argument)?;
    with(|g| g.tree_create(&meshes, &parents, &rest, &joints)).map(Value::Int)
}

pub(crate) fn pose(args: &[Value]) -> Result<Value, OwnedError> {
    let tree = id(&args[0])?;
    let values = floats(&args[1])?;
    with(|g| g.tree_pose(tree, &values))?;
    Ok(Value::Int(tree))
}
