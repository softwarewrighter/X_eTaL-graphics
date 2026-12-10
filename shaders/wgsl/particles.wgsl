// Particles: a quad an instance facing the eye (the camera's right and
// up), a soft round spot of the particle's color, added to what is
// behind (so their order does not matter), tested against depth but
// not written.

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

struct Particle {
    // x y z, size (meters across)
    @location(0) place: vec4<f32>,
    // linear r g b, alpha
    @location(1) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) k: u32, p: Particle) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let c = corners[k];
    let half = 0.5 * p.place.w;
    let world = p.place.xyz + (camera.right.xyz * c.x + camera.up.xyz * c.y) * half;
    var out: VertexOut;
    out.clip = camera.mvp * vec4<f32>(world, 1.0);
    out.corner = c;
    out.color = p.color;
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let spot = 1.0 - smoothstep(0.0, 1.0, length(v.corner));
    return vec4<f32>(v.color.rgb * v.color.a * spot * spot, 0.0);
}
