// The frame's point lights, by clustered forward shading, appended to
// every lit shader after lib/shade.wgsl (graphics-lights binds them as
// group 1, graphics-clusters makes the lists). The view is cut into
// tiles across and slices into it; a pixel shades with the lights its
// cluster lists, each fading to nothing at its radius.

struct LightFrame {
    view_projection: mat4x4<f32>,
    // lights, tiles across, tiles up, slices
    count: vec4<u32>,
    // the nearest slice's depth, slices per natural log of depth, how
    // much the sun is dimmed (0 not at all, 1 out)
    depth: vec4<f32>,
};

struct PointLight {
    // x y z radius
    place: vec4<f32>,
    color: vec4<f32>,
};

@group(1) @binding(0) var<uniform> light_frame: LightFrame;
@group(1) @binding(1) var<storage, read> light_list: array<PointLight>;
@group(1) @binding(2) var<storage, read> light_ranges: array<vec2<u32>>;
@group(1) @binding(3) var<storage, read> light_numbers: array<u32>;

// The tile at `ndc` (-1 to 1) of `tiles` across.
fn light_tile(ndc: f32, tiles: u32) -> u32 {
    return u32(clamp(floor((ndc * 0.5 + 0.5) * f32(tiles)), 0.0, f32(tiles - 1u)));
}

// The cluster `world` falls in (as graphics-clusters' cluster_of).
fn light_cluster(world: vec3<f32>) -> u32 {
    let clip = light_frame.view_projection * vec4<f32>(world, 1.0);
    let ndc = clip.xy / clip.w;
    let near = light_frame.depth.x;
    let deep = floor(log(max(clip.w, near) / near) * light_frame.depth.y);
    let slice = u32(clamp(deep, 0.0, f32(light_frame.count.w - 1u)));
    let x = light_tile(ndc.x, light_frame.count.y);
    let y = light_tile(ndc.y, light_frame.count.z);
    return (slice * light_frame.count.z + y) * light_frame.count.y + x;
}

// The light the point lights give `base` at `world` (normal `normal`,
// toward the eye `v`).
fn point_lights(base: vec3<f32>, normal: vec3<f32>, world: vec3<f32>, v: vec3<f32>, surface: vec4<f32>) -> vec3<f32> {
    if light_frame.count.x == 0u {
        return vec3<f32>(0.0);
    }
    let range = light_ranges[light_cluster(world)];
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < range.y; i = i + 1u) {
        let light = light_list[light_numbers[range.x + i]];
        let to = light.place.xyz - world;
        let d = length(to);
        let fade = clamp(1.0 - pow(d / light.place.w, 4.0), 0.0, 1.0);
        let reach = fade * fade / (1.0 + d * d);
        sum = sum + brdf(base, normal, to / max(d, 0.0001), v, surface) * light.color.rgb * reach;
    }
    return sum;
}
