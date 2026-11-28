// The cube: transformed by a uniform model-view-projection, shaded by
// Lambert's law (diffuse light proportional to the cosine between the
// surface normal and the light direction) plus a little ambient light.

struct Camera {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
};

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip = camera.mvp * vec4<f32>(v.position, 1.0);
    out.normal = (camera.model * vec4<f32>(v.normal, 0.0)).xyz;
    out.color = v.color;
    return out;
}

const LIGHT: vec3<f32> = vec3<f32>(0.4, 0.8, 0.6);
const AMBIENT: f32 = 0.15;

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let diffuse = max(dot(normalize(v.normal), normalize(LIGHT)), 0.0);
    return vec4<f32>(v.color * (AMBIENT + (1.0 - AMBIENT) * diffuse), 1.0);
}
