// Lit meshes (the cube, the walk scene's level): transformed by a
// uniform model-view-projection, textured from a layer of the materials
// array (layer 0 is white: the color alone), shaded by its surface
// (lib/shade.wgsl, appended: diffuse for a plain surface, glTF's
// metal-roughness for a material), then faded into fog with distance
// from the eye (fog.w is the density; 0 is none). Its alpha is the
// surface's: a translucent mesh is drawn blended.
// A mesh may give off light of its own (glow, linear r g b): added after
// the lighting and before the fog, so it shows in the dark but fades in fog.
// A glTF mesh's texture maps (lib/maps.wgsl, appended) color, light and
// bend its surface.

struct Camera {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    eye: vec4<f32>,
    fog: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    glow: vec4<f32>,
    surface: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var materials: texture_2d_array<f32>;
@group(0) @binding(2) var materials_sampler: sampler;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) layer: u32,
    @location(9) tangent: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) layer: u32,
    @location(4) world: vec3<f32>,
    @location(6) tangent: vec4<f32>,
};

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip = camera.mvp * vec4<f32>(v.position, 1.0);
    out.normal = (camera.model * vec4<f32>(v.normal, 0.0)).xyz;
    out.color = v.color;
    out.uv = v.uv;
    out.layer = v.layer;
    out.world = (camera.model * vec4<f32>(v.position, 1.0)).xyz;
    out.tangent = vec4<f32>((camera.model * vec4<f32>(v.tangent.xyz, 0.0)).xyz, v.tangent.w);
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let texel = textureSample(materials, materials_sampler, v.uv, v.layer).rgb;
    let maps = mapped(v.uv, materials_sampler, v.normal, v.tangent, camera.surface);
    let base = v.color * texel * maps.base.rgb;
    let lit = shade(base, maps.normal, v.world, camera.eye.xyz, maps.surface, maps.occlusion) + camera.glow.rgb * maps.glow;
    let clear = exp(-camera.fog.w * distance(v.world, camera.eye.xyz));
    return vec4<f32>(mix(camera.fog.rgb, lit, clear), camera.surface.z);
}
