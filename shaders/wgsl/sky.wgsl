// The sky: one triangle over the whole view, drawn first; each pixel's
// direction from the eye picks its color, the zenith's overhead fading
// to the horizon's and down to the ground's, with the sun (the
// direction lib/shade.wgsl lights from) as a soft disc.

struct Sky {
    // clip to world
    inverse: mat4x4<f32>,
    eye: vec4<f32>,
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    ground: vec4<f32>,
    // its direction (x y z) and the cosine of its radius
    sun: vec4<f32>,
};

@group(0) @binding(0) var<uniform> sky: Sky;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) k: u32) -> VertexOut {
    let ndc = vec2<f32>(f32((k << 1u) & 2u) * 2.0 - 1.0, f32(k & 2u) * 2.0 - 1.0);
    var out: VertexOut;
    out.clip = vec4<f32>(ndc, 1.0, 1.0);
    out.ndc = ndc;
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let far = sky.inverse * vec4<f32>(v.ndc, 1.0, 1.0);
    let dir = normalize(far.xyz / far.w - sky.eye.xyz);
    var color = mix(sky.horizon.rgb, sky.zenith.rgb, sqrt(max(dir.y, 0.0)));
    if dir.y < 0.0 {
        color = mix(sky.horizon.rgb, sky.ground.rgb, sqrt(-dir.y));
    }
    let toward = dot(dir, sky.sun.xyz);
    let disc = smoothstep(sky.sun.w - 0.0004, sky.sun.w + 0.0004, toward);
    let halo = 0.25 * pow(max(toward, 0.0), 64.0);
    color = color + vec3<f32>(1.0, 0.95, 0.85) * (disc + halo);
    return vec4<f32>(color, 1.0);
}
