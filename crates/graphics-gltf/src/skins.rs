//! Skins read: a primitive's JOINTS_0 and WEIGHTS_0 as influences (four
//! joints a vertex at most), a skin's joints counted as the tree counts
//! its nodes with its inverse bind matrices (none given: where each
//! joint stands), and every skinned node checked against its mesh.

use glam::Mat4;
use graphics_skin::{Influence, Skin};

use crate::Model;

/// A primitive's influences, one a vertex, or none when it has no
/// JOINTS_0 and WEIGHTS_0.
pub(crate) fn influences(
    p: &gltf::Primitive,
    blob: &[u8],
) -> Result<Option<Vec<Influence>>, String> {
    let reader = p.reader(|_| Some(blob));
    if reader.read_joints(1).is_some() || reader.read_weights(1).is_some() {
        return Err(
            "JOINTS_1 and WEIGHTS_1: more than four joints a vertex are not supported yet".into(),
        );
    }
    let (joints, weights) = match (reader.read_joints(0), reader.read_weights(0)) {
        (None, None) => return Ok(None),
        (Some(j), Some(w)) => (j.into_u16(), w.into_f32()),
        (Some(_), None) => return Err("JOINTS_0 without WEIGHTS_0".into()),
        (None, Some(_)) => return Err("WEIGHTS_0 without JOINTS_0".into()),
    };
    joints
        .zip(weights)
        .enumerate()
        .map(|(k, (j, w))| {
            Influence::new(j.map(u32::from), w).map_err(|e| format!("vertex {}: {e}", k + 1))
        })
        .collect::<Result<Vec<_>, String>>()
        .map(Some)
}

/// The file's skins, their joints by `places` (a glTF node's place in
/// the tree, if it is in the scene).
pub(crate) fn read(
    doc: &gltf::Document,
    blob: &[u8],
    places: &[Option<usize>],
) -> Result<Vec<Skin>, String> {
    doc.skins()
        .map(|skin| {
            let name = format!("skin {} ({})", skin.index(), skin.name().unwrap_or(""));
            let joints = skin
                .joints()
                .map(|j| {
                    places[j.index()].ok_or_else(|| {
                        format!("{name}: joint node {} is not in the scene", j.index())
                    })
                })
                .collect::<Result<Vec<usize>, String>>()?;
            let binds: Vec<Mat4> = match skin.reader(|_| Some(blob)).read_inverse_bind_matrices() {
                Some(list) => list.map(|m| Mat4::from_cols_array_2d(&m)).collect(),
                None => vec![Mat4::IDENTITY; joints.len()],
            };
            Skin::new(joints, binds).map_err(|e| format!("{name}: {e}"))
        })
        .collect()
}

/// Every skinned node's mesh has influences, each to a joint of its
/// skin.
pub(crate) fn check(model: &Model) -> Result<(), String> {
    for (k, node) in model.nodes.iter().enumerate() {
        let (Some(skin), Some(mesh)) = (node.skin, node.mesh) else {
            continue;
        };
        let name = format!("node {} ({})", k + 1, node.name);
        let Some(influences) = &model.meshes[mesh].influences else {
            return Err(format!(
                "{name}: skinned, but mesh {mesh} has no JOINTS_0 and WEIGHTS_0"
            ));
        };
        model.skins[skin]
            .check(influences)
            .map_err(|e| format!("{name}: {e}"))?;
    }
    Ok(())
}
