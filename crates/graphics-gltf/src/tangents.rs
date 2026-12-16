//! Tangents for a normal map whose mesh has none: per triangle from its
//! positions and texture coordinates, summed at each vertex, then made
//! square to the normal; w is the bitangent's sign. The bitangent runs
//! toward the image's up (glTF's texture coordinates grow downward), as
//! glTF's own tangents do.

use graphics_math::Vertex;

/// Fill `vertices`' tangents from the triangles `indices` make.
pub(crate) fn compute(vertices: &mut [Vertex], indices: &[u32]) {
    let n = vertices.len();
    let (mut tan, mut bit) = (vec![[0.0f32; 3]; n], vec![[0.0f32; 3]; n]);
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    for tri in indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| i as usize);
        if a.max(b).max(c) >= n {
            continue;
        }
        let (p, q) = (vertices[a].position, vertices[a].uv);
        let (e1, e2) = (sub(vertices[b].position, p), sub(vertices[c].position, p));
        // the image's up is v's minus
        let (du1, dv1) = (vertices[b].uv[0] - q[0], q[1] - vertices[b].uv[1]);
        let (du2, dv2) = (vertices[c].uv[0] - q[0], q[1] - vertices[c].uv[1]);
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() < 1e-12 {
            continue;
        }
        let r = 1.0 / det;
        let t: [f32; 3] = std::array::from_fn(|i| (e1[i] * dv2 - e2[i] * dv1) * r);
        let s: [f32; 3] = std::array::from_fn(|i| (e2[i] * du1 - e1[i] * du2) * r);
        for k in [a, b, c] {
            (0..3).for_each(|i| {
                tan[k][i] += t[i];
                bit[k][i] += s[i];
            });
        }
    }
    for (k, v) in vertices.iter_mut().enumerate() {
        v.tangent = square(v.normal, tan[k], bit[k]);
    }
}

/// Tangent `t` made square to normal `n` and unit, with the sign that
/// makes n x t run along `b`; all 0 if `t` is lost in `n`.
fn square(n: [f32; 3], t: [f32; 3], b: [f32; 3]) -> [f32; 4] {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let along = dot(n, t);
    let o: [f32; 3] = std::array::from_fn(|i| t[i] - n[i] * along);
    let len = dot(o, o).sqrt();
    if len < 1e-8 {
        return [0.0; 4];
    }
    let cross = [
        n[1] * o[2] - n[2] * o[1],
        n[2] * o[0] - n[0] * o[2],
        n[0] * o[1] - n[1] * o[0],
    ];
    let w = if dot(cross, b) < 0.0 { -1.0 } else { 1.0 };
    [o[0] / len, o[1] / len, o[2] / len, w]
}
