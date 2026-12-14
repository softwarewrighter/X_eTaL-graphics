// A frame drawn in high dynamic range finished for the screen: its
// ambient occlusion (blurred over the 4 by 4 tile its pattern turns
// over) darkening it, its bloom mixed in, scaled by the exposure and
// tonemapped (Khronos PBR Neutral, so colors up to about 0.8 stay as
// they were). Unprocessed (finish.w 0), it is copied as it is.

struct Finish {
    // exposure, bloom (the share of the bloom's light), occlusion
    // (how much it darkens), and 1 if processed
    settings: vec4<f32>,
    // how many bloom levels were summed
    levels: vec4<f32>,
};

@group(0) @binding(0) var<uniform> finish: Finish;
@group(0) @binding(1) var frame: texture_2d<f32>;
@group(0) @binding(2) var bloom: texture_2d<f32>;
@group(0) @binding(3) var occluded: texture_2d<f32>;
@group(0) @binding(4) var linear: sampler;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VertexOut {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var out: VertexOut;
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

// Khronos PBR Neutral (2024).
fn neutral(color: vec3<f32>) -> vec3<f32> {
    let start = 0.76;
    let x = min(color.r, min(color.g, color.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    var c = color - offset;
    let peak = max(c.r, max(c.g, c.b));
    if peak < start {
        return c;
    }
    let d = 1.0 - start;
    let top = 1.0 - d * d / (peak + d - start);
    c = c * (top / peak);
    let g = 1.0 - 1.0 / (0.15 * (peak - top) + 1.0);
    return mix(c, vec3<f32>(top), g);
}

// The occlusion at `p`, the mean of the 4 by 4 pixels about it.
fn occlusion_at(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(occluded));
    var sum = 0.0;
    for (var y = -2; y < 2; y = y + 1) {
        for (var x = -2; x < 2; x = x + 1) {
            let at = clamp(p + vec2<i32>(x, y), vec2<i32>(0), size - 1);
            sum = sum + textureLoad(occluded, at, 0).r;
        }
    }
    return sum / 16.0;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let p = vec2<i32>(v.position.xy);
    var color = textureLoad(frame, p, 0).rgb;
    if finish.settings.w == 0.0 {
        return vec4<f32>(color, 1.0);
    }
    color = color * mix(1.0, occlusion_at(p), finish.settings.z);
    let glow = textureSampleLevel(bloom, linear, v.uv, 0.0).rgb / finish.levels.x;
    color = mix(color, glow, finish.settings.y);
    return vec4<f32>(neutral(max(color * finish.settings.x, vec3<f32>(0.0))), 1.0);
}
