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
    // much the sun is dimmed (0 not at all, 1 out), how much the light
    // from all around is (AMBIENT less it)
    depth: vec4<f32>,
    // each of the sun's cascades: world to its map
    cascades: array<mat4x4<f32>, 3>,
    // the view depth each cascade ends at; a sun map's texel (1 / size)
    splits: vec4<f32>,
    // whether the sun casts shadows (1); how many lights do (the first);
    // whether things are lit from an environment (1)
    shadow: vec4<u32>,
    // a face map's texel (1 / size); the normal offset in texels
    bias: vec4<f32>,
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
@group(1) @binding(4) var<storage, read> light_faces: array<mat4x4<f32>>;
@group(1) @binding(5) var sun_maps: texture_depth_2d_array;
@group(1) @binding(6) var face_maps: texture_depth_2d_array;
@group(1) @binding(7) var shadow_sampler: sampler_comparison;
// the environment: blurred for roughness 0 to 1 over its levels, and
// the light it gives a diffuse surface facing each way
@group(1) @binding(8) var env_levels: texture_2d<f32>;
@group(1) @binding(9) var env_irradiance: texture_2d<f32>;
@group(1) @binding(10) var env_sampler: sampler;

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
        let number = light_numbers[range.x + i];
        let shadow = point_shadow(number, light.place.xyz, world, normal);
        sum = sum + brdf(base, normal, to / max(d, 0.0001), v, surface) * light.color.rgb * reach * shadow;
    }
    return sum;
}

// How much light reaches `clip` (a point in layer `layer` of `map`),
// from 0 to 1: nine comparisons a texel apart, so edges are soft.
fn shadow_lookup(map: texture_depth_2d_array, clip: vec4<f32>, layer: u32, texel: f32) -> f32 {
    let ndc = clip.xyz / clip.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if clip.w <= 0.0 || any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || ndc.z > 1.0 {
        return 1.0;
    }
    var lit = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let at = uv + vec2<f32>(f32(x), f32(y)) * texel;
            lit = lit + textureSampleCompareLevel(map, shadow_sampler, at, layer, ndc.z);
        }
    }
    return lit / 9.0;
}

// How much of the sun reaches `world` (normal `normal`): from the
// cascade its depth falls in; beyond the last, all of it.
fn sun_shadow(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    if light_frame.shadow.x == 0u {
        return 1.0;
    }
    let depth = (light_frame.view_projection * vec4<f32>(world, 1.0)).w;
    var k = 3u;
    for (var i = 0u; i < 3u; i = i + 1u) {
        if k == 3u && depth < light_frame.splits[i] {
            k = i;
        }
    }
    if k == 3u {
        return 1.0;
    }
    let m = light_frame.cascades[k];
    // the cascade's half width is 1 / the length of its first row
    let across = 2.0 / length(vec3<f32>(m[0].x, m[1].x, m[2].x));
    let offset = across * light_frame.splits.w * light_frame.bias.y;
    let clip = m * vec4<f32>(world + normalize(normal) * offset, 1.0);
    return shadow_lookup(sun_maps, clip, k, light_frame.splits.w);
}

// Which face of a light sees direction `d`: its largest axis (+x -x
// +y -y +z -z), as graphics-cascades' face_of.
fn light_face(d: vec3<f32>) -> u32 {
    let a = abs(d);
    if a.x >= a.y && a.x >= a.z {
        return select(0u, 1u, d.x < 0.0);
    }
    if a.y >= a.z {
        return select(2u, 3u, d.y < 0.0);
    }
    return select(4u, 5u, d.z < 0.0);
}

// How much of light `number` (at `at`) reaches `world`: all of it
// unless it is one of the first lights, which cast shadows.
fn point_shadow(number: u32, at: vec3<f32>, world: vec3<f32>, normal: vec3<f32>) -> f32 {
    if number >= light_frame.shadow.y {
        return 1.0;
    }
    let d = distance(world, at);
    let offset = 2.0 * d * light_frame.bias.x * light_frame.bias.y;
    let p = world + normalize(normal) * offset;
    let layer = number * 6u + light_face(p - at);
    let clip = light_faces[layer] * vec4<f32>(p, 1.0);
    return shadow_lookup(face_maps, clip, layer, light_frame.bias.x);
}
