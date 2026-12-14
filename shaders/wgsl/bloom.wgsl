// Bloom: a frame halved level by level (13 taps a texel, Jimenez 2014,
// so bright points do not flicker), then each level spread over the one
// above it (a 3 by 3 tent) and added to it. The composite takes the
// first level, all the levels' light summed.

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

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

// The source `x` `y` of its texels from `uv`.
fn tap(uv: vec2<f32>, x: f32, y: f32) -> vec3<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(source));
    // as bright as a lit thing can be, so one hot texel cannot swamp it
    return min(textureSampleLevel(source, source_sampler, uv + vec2<f32>(x, y) * texel, 0.0).rgb, vec3<f32>(64.0));
}

@fragment
fn fs_down(v: VertexOut) -> @location(0) vec4<f32> {
    let uv = v.uv;
    let corners = tap(uv, -2.0, -2.0) + tap(uv, 2.0, -2.0) + tap(uv, -2.0, 2.0) + tap(uv, 2.0, 2.0);
    let sides = tap(uv, 0.0, -2.0) + tap(uv, 0.0, 2.0) + tap(uv, -2.0, 0.0) + tap(uv, 2.0, 0.0);
    let inner = tap(uv, -1.0, -1.0) + tap(uv, 1.0, -1.0) + tap(uv, -1.0, 1.0) + tap(uv, 1.0, 1.0);
    let color = tap(uv, 0.0, 0.0) * 0.125 + corners * 0.03125 + sides * 0.0625 + inner * 0.125;
    return vec4<f32>(color, 1.0);
}

@fragment
fn fs_up(v: VertexOut) -> @location(0) vec4<f32> {
    let uv = v.uv;
    let corners = tap(uv, -1.0, -1.0) + tap(uv, 1.0, -1.0) + tap(uv, -1.0, 1.0) + tap(uv, 1.0, 1.0);
    let sides = tap(uv, 0.0, -1.0) + tap(uv, 0.0, 1.0) + tap(uv, -1.0, 0.0) + tap(uv, 1.0, 0.0);
    let color = (tap(uv, 0.0, 0.0) * 4.0 + sides * 2.0 + corners) / 16.0;
    return vec4<f32>(color, 1.0);
}
