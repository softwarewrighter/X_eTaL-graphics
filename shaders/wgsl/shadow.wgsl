// Shadow maps (graphics-shadows): depth only, seen from the sun's
// cascade or a light's face whose matrix the layer group holds. A lit
// mesh (vs_mesh) or a set's instances (vs_yaw, vs_full: placed as
// instanced.wgsl places them) are put in the world by their own camera
// uniforms' model, then seen through the layer's matrix.

struct Placing {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> placing: Placing;
@group(1) @binding(0) var<uniform> layer: mat4x4<f32>;

fn seen(world: vec3<f32>) -> vec4<f32> {
    return layer * placing.model * vec4<f32>(world, 1.0);
}

@vertex
fn vs_mesh(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return seen(position);
}

@vertex
fn vs_yaw(
    @location(0) position: vec3<f32>,
    @location(5) place: vec3<f32>,
    @location(6) yaw: f32,
    @location(7) scale: f32,
) -> @builtin(position) vec4<f32> {
    let c = cos(radians(yaw));
    let s = sin(radians(yaw));
    let p = position;
    let turned = vec3<f32>(p.x * c - p.z * s, p.y, p.x * s + p.z * c);
    return seen(place + scale * turned);
}

@vertex
fn vs_full(
    @location(0) position: vec3<f32>,
    @location(5) place: vec3<f32>,
    @location(6) turn: vec4<f32>,
    @location(7) scale: vec3<f32>,
) -> @builtin(position) vec4<f32> {
    let size = length(turn);
    let shown = size > 0.0;
    let q = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), turn / size, shown);
    let v = select(vec3<f32>(0.0), scale, shown) * position;
    let t = 2.0 * cross(q.xyz, v);
    return seen(place + v + q.w * t + cross(q.xyz, t));
}
