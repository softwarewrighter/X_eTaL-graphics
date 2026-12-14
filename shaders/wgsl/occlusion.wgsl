// Ambient occlusion from the depth of a frame (SSAO): each pixel's
// point in the world, its normal from its neighbors', and how many of
// 16 points in the half ball above it, out to RADIUS, are behind what
// was drawn there. Its pattern turns over a 4 by 4 tile of pixels, so
// the composite's 4 by 4 blur takes the pattern out.

struct Occlusion {
    // world to clip, and back
    world_to_clip: mat4x4<f32>,
    clip_to_world: mat4x4<f32>,
    eye: vec4<f32>,
};

@group(0) @binding(0) var<uniform> occlusion: Occlusion;
@group(0) @binding(1) var depth: texture_depth_multisampled_2d;

const RADIUS: f32 = 0.6;
const SAMPLES: u32 = 16u;
const PI: f32 = 3.14159265;

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
}

// The point drawn at pixel `p` (and its depth in w).
fn world_at(p: vec2<i32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(depth));
    let at = clamp(p, vec2<i32>(0), size - 1);
    let d = textureLoad(depth, at, 0);
    let uv = (vec2<f32>(at) + 0.5) / vec2<f32>(size);
    let clip = occlusion.clip_to_world * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    return vec4<f32>(clip.xyz / clip.w, d);
}

// The nearer of two steps across a surface (so edges do not bend it).
fn step_of(center: vec3<f32>, before: vec3<f32>, after: vec3<f32>) -> vec3<f32> {
    let back = center - before;
    let ahead = after - center;
    return select(ahead, back, dot(back, back) < dot(ahead, ahead));
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(frag.xy);
    let here = world_at(p);
    if here.w >= 1.0 {
        return vec4<f32>(1.0);
    }
    let o = here.xyz;
    let across = step_of(o, world_at(p - vec2<i32>(1, 0)).xyz, world_at(p + vec2<i32>(1, 0)).xyz);
    let down = step_of(o, world_at(p - vec2<i32>(0, 1)).xyz, world_at(p + vec2<i32>(0, 1)).xyz);
    var n = normalize(cross(across, down));
    let to_eye = occlusion.eye.xyz - o;
    if dot(n, to_eye) < 0.0 {
        n = -n;
    }
    // a basis about n (Duff et al. 2017), turned by the pixel's place in its tile
    let s = select(-1.0, 1.0, n.z >= 0.0);
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    let t0 = vec3<f32>(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
    let b0 = vec3<f32>(b, s + n.y * n.y * a, -n.y);
    let tile = u32(p.x & 3) + 4u * u32(p.y & 3);
    let turn = f32((tile * 7u) & 15u) / 16.0 * 2.0 * PI;
    let t = cos(turn) * t0 + sin(turn) * b0;
    let bt = cross(n, t);
    let far = length(to_eye);
    var hidden = 0.0;
    for (var i = 0u; i < SAMPLES; i = i + 1u) {
        // a spiral over the half ball, nearer points more often
        let k = (f32(i) + 0.5) / f32(SAMPLES);
        let up = sqrt(1.0 - k);
        let out = sqrt(k);
        let around = f32(i) * 2.39996;
        let reach = RADIUS * mix(0.1, 1.0, k * k);
        let q = o + (t * cos(around) * out + bt * sin(around) * out + n * up) * reach;
        let clip = occlusion.world_to_clip * vec4<f32>(q, 1.0);
        let uv = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
        if any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) {
            continue;
        }
        let size = vec2<f32>(textureDimensions(depth));
        let drawn = world_at(vec2<i32>(uv * size));
        let in_front = length(occlusion.eye.xyz - drawn.xyz);
        let near = smoothstep(0.0, 1.0, RADIUS / max(abs(far - in_front), 0.0001));
        hidden = hidden + select(0.0, near, in_front < length(occlusion.eye.xyz - q) - 0.02);
    }
    let open = 1.0 - hidden / f32(SAMPLES);
    return vec4<f32>(open * open);
}
