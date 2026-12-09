//! Node trees: made from arrays (a mesh and parent a node, rest rows,
//! optionally joints) or loaded from a GLB, posed a frame at a time by
//! joint angles or local rows; nodes found by name, rest rows read back.

use graphics_ops::split_rows;
use xetal_ext_graphics_state::{floats, id, ints, with};
use xetal_ext_sdk::{Array, ArrayData, OwnedError, Value, text};

pub fn tree(args: &[Value]) -> Result<Value, OwnedError> {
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

pub fn pose(args: &[Value]) -> Result<Value, OwnedError> {
    let tree = id(&args[0])?;
    let values = floats(&args[1])?;
    with(|g| g.tree_pose(tree, &values))?;
    Ok(Value::Int(tree))
}

pub fn gltf(args: &[Value]) -> Result<Value, OwnedError> {
    let path = text(&args[0])?;
    with(|g| g.trees().gltf(&path)).map(Value::Int)
}

pub fn node(args: &[Value]) -> Result<Value, OwnedError> {
    let (tree, name) = (id(&args[0])?, text(&args[1])?);
    with(|g| g.trees().node(tree, &name)).map(Value::Int)
}

pub fn rest(args: &[Value]) -> Result<Value, OwnedError> {
    let tree = id(&args[0])?;
    let rows = with(|g| g.trees().rest(tree))?;
    let shape = vec![rows.len() / 13, 13];
    let array = Array::new(shape, ArrayData::Float(rows))
        .map_err(|e| OwnedError::failure(e.to_string()))?;
    Ok(Value::Array(array))
}
