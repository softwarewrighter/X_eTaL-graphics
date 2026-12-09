// Lit meshes (the cube, the walk scene's level): transformed by a
// uniform model-view-projection, textured from a layer of the materials
// array (layer 0 is white: the color alone), shaded by Lambert's law
// (diffuse light proportional to the cosine between the surface normal
// and the light direction) plus a little ambient light, then faded
// into fog with distance from the eye (fog.w is the density; 0 is none).
// A mesh may give off light of its own (glow, linear r g b): added after
// the lighting and before the fog, so it shows in the dark but fades in fog.

struct Camera {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    eye: vec4<f32>,
    fog: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    glow: vec4<f32>,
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
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) layer: u32,
    @location(4) world: vec3<f32>,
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
    return out;
}

const LIGHT: vec3<f32> = vec3<f32>(0.4, 0.8, 0.6);
const AMBIENT: f32 = 0.15;

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let texel = textureSample(materials, materials_sampler, v.uv, v.layer).rgb;
    let diffuse = max(dot(normalize(v.normal), normalize(LIGHT)), 0.0);
    let lit = v.color * texel * (AMBIENT + (1.0 - AMBIENT) * diffuse) + camera.glow.rgb;
    let clear = exp(-camera.fog.w * distance(v.world, camera.eye.xyz));
    return vec4<f32>(mix(camera.fog.rgb, lit, clear), 1.0);
}
