// A glTF material's texture maps, appended to every lit shader after
// lib/lights.wgsl (group 0, beside the camera and the materials array):
// base color and emissive (sRGB), metal-roughness (glTF's: roughness in
// green, metallic in blue), the normal map (tangent space, its scale
// already applied) and occlusion (red, its strength already applied).
// A mesh without a map has a 1x1 plain one (white, or the flat normal),
// so the maps change nothing; a mesh without tangents keeps its normal.

@group(0) @binding(3) var base_map: texture_2d<f32>;
@group(0) @binding(4) var metal_rough_map: texture_2d<f32>;
@group(0) @binding(5) var emissive_map: texture_2d<f32>;
@group(0) @binding(6) var normal_map: texture_2d<f32>;
@group(0) @binding(7) var occlusion_map: texture_2d<f32>;

struct Mapped {
    // the base color's factor
    base: vec4<f32>,
    // the surface as shade() takes it, its metallic and roughness mapped
    surface: vec4<f32>,
    // the emissive light's factor
    glow: vec3<f32>,
    normal: vec3<f32>,
    occlusion: f32,
};

// The maps at `uv` (sampled by `s`) on a surface with normal `n` and
// tangent `t` (w the bitangent's sign; all 0: no normal map).
fn mapped(uv: vec2<f32>, s: sampler, n: vec3<f32>, t: vec4<f32>, surface: vec4<f32>) -> Mapped {
    var out: Mapped;
    out.base = textureSample(base_map, s, uv);
    let mr = textureSample(metal_rough_map, s, uv);
    out.surface = vec4<f32>(surface.x * mr.b, surface.y * mr.g, surface.z, surface.w);
    out.glow = textureSample(emissive_map, s, uv).rgb;
    out.occlusion = textureSample(occlusion_map, s, uv).r;
    let m = textureSample(normal_map, s, uv).xyz * 2.0 - 1.0;
    let normal = normalize(n);
    let along = t.xyz - normal * dot(normal, t.xyz);
    let has = dot(along, along) > 1e-12;
    let tangent = normalize(select(vec3<f32>(1.0, 0.0, 0.0), along, has));
    let bitangent = cross(normal, tangent) * select(1.0, t.w, t.w != 0.0);
    out.normal = select(normal, normalize(tangent * m.x + bitangent * m.y + normal * m.z), has);
    return out;
}
