// Sprites: upright quads that turn to face the camera about the
// vertical axis (camera.right, and up), one instance a sprite standing
// at its base; textured from the sprite art, cut out where alpha is
// below a half, unlit, faded into fog as the lit meshes are.

struct Camera {
    mvp: mat4x4<f32>,
    model: mat4x4<f32>,
    eye: vec4<f32>,
    fog: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var art: texture_2d_array<f32>;
@group(0) @binding(2) var art_sampler: sampler;

struct Instance {
    @location(0) position: vec3<f32>,
    @location(1) size: vec2<f32>,
    @location(2) layer: u32,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) layer: u32,
    @location(2) world: vec3<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32, s: Instance) -> VertexOut {
    // two triangles, x from -1/2 to 1/2 across, y from 0 to 1 up
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-0.5, 0.0), vec2<f32>(0.5, 0.0), vec2<f32>(0.5, 1.0),
        vec2<f32>(-0.5, 0.0), vec2<f32>(0.5, 1.0), vec2<f32>(-0.5, 1.0),
    );
    let c = corners[index];
    let world = s.position
        + camera.right.xyz * (c.x * s.size.x)
        + camera.up.xyz * (c.y * s.size.y);
    var out: VertexOut;
    out.clip = camera.mvp * vec4<f32>(world, 1.0);
    out.uv = vec2<f32>(c.x + 0.5, 1.0 - c.y);
    out.layer = s.layer;
    out.world = world;
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let texel = textureSample(art, art_sampler, v.uv, v.layer);
    if texel.a < 0.5 {
        discard;
    }
    let clear = exp(-camera.fog.w * distance(v.world, camera.eye.xyz));
    return vec4<f32>(mix(camera.fog.rgb, texel.rgb, clear), 1.0);
}
