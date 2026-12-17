//! Skinning on the CPU: each vertex moved by the blend of its joints'
//! matrices; its normal by the blend's cofactor (square to the surface
//! when it stretches, and out of it when it mirrors), its tangent by the
//! blend itself. Color, texture coordinates and layer are kept. The
//! GPU pass (shaders/wgsl/skin.wgsl) does the same.

use glam::{Mat3, Mat4, Vec3};
use graphics_math::Vertex;

use crate::Influence;

/// `rest` skinned by its `influences` (one a vertex) and the joint
/// `matrices`.
pub fn skinned(rest: &[Vertex], influences: &[Influence], matrices: &[Mat4]) -> Vec<Vertex> {
    rest.iter()
        .zip(influences)
        .map(|(v, i)| {
            let m = blend(i, matrices);
            let linear = Mat3::from_mat4(m);
            let t = linear * Vec3::from_slice(&v.tangent[..3]);
            Vertex {
                position: m.transform_point3(v.position.into()).into(),
                normal: unit(cofactor(linear) * Vec3::from(v.normal)).into(),
                tangent: unit(t).extend(v.tangent[3]).into(),
                ..*v
            }
        })
        .collect()
}

/// The weighted sum of the joints' matrices.
fn blend(i: &Influence, matrices: &[Mat4]) -> Mat4 {
    let last = matrices.len().saturating_sub(1);
    (0..4).fold(Mat4::ZERO, |sum, k| {
        let m = matrices
            .get((i.joints[k] as usize).min(last))
            .copied()
            .unwrap_or(Mat4::IDENTITY);
        sum + m * i.weights[k]
    })
}

/// The cofactor matrix (the determinant times the inverse transpose,
/// signed so that a mirror keeps normals outward): what normals turn by.
fn cofactor(m: Mat3) -> Mat3 {
    let c = Mat3::from_cols(
        m.y_axis.cross(m.z_axis),
        m.z_axis.cross(m.x_axis),
        m.x_axis.cross(m.y_axis),
    );
    c * m.determinant().signum()
}

/// `v` made unit length, or left as it is when it is 0.
fn unit(v: Vec3) -> Vec3 {
    v.normalize_or(v)
}
