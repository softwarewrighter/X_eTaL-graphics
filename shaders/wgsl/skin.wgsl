// Skinning (crates/graphics-skinning): each vertex moved by the blend of
// its joints' matrices, its normal by the blend's cofactor (square to a
// stretched surface, outward through a mirror), its tangent by the
// blend; the rest of the vertex (color, texture coordinates, layer, the
// tangent's sign) is the posed buffer's own, written once at rest. The
// same as graphics-skin's `skinned`, the reference it is tested against.

struct Influence {
    joints: vec4<u32>,
    weights: vec4<f32>,
}

// Vertices as words, 16 a vertex (graphics-math's Vertex): position at
// 0, normal at 3, tangent at 12.
const WORDS: u32 = 16u;

@group(0) @binding(0) var<storage, read> rest: array<u32>;
@group(0) @binding(1) var<storage, read> influences: array<Influence>;
@group(0) @binding(2) var<storage, read> joints: array<mat4x4<f32>>;
@group(0) @binding(3) var<storage, read_write> posed: array<u32>;

fn read3(at: u32) -> vec3<f32> {
    return vec3<f32>(bitcast<f32>(rest[at]), bitcast<f32>(rest[at + 1u]), bitcast<f32>(rest[at + 2u]));
}

fn write3(at: u32, v: vec3<f32>) {
    posed[at] = bitcast<u32>(v.x);
    posed[at + 1u] = bitcast<u32>(v.y);
    posed[at + 2u] = bitcast<u32>(v.z);
}

// v made unit length, or left as it is when it is 0.
fn unit(v: vec3<f32>) -> vec3<f32> {
    let l = length(v);
    return select(v, v / l, l > 0.0);
}

@compute @workgroup_size(64)
fn cs_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let k = id.x;
    if k >= arrayLength(&influences) {
        return;
    }
    let i = influences[k];
    let last = arrayLength(&joints) - 1u;
    var m = mat4x4<f32>(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0));
    for (var j = 0u; j < 4u; j = j + 1u) {
        m = m + joints[min(i.joints[j], last)] * i.weights[j];
    }
    let at = k * WORDS;
    let l = mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz);
    let c = mat3x3<f32>(cross(l[1], l[2]), cross(l[2], l[0]), cross(l[0], l[1])) * sign(determinant(l));
    write3(at, (m * vec4<f32>(read3(at), 1.0)).xyz);
    write3(at + 3u, unit(c * read3(at + 3u)));
    write3(at + 12u, unit(l * read3(at + 12u)));
}
