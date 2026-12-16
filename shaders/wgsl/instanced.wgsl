// Instances of a lit mesh (lit.wgsl's vertices, materials and light),
// one draw for them all: each instance turned about the vertical axis
// by its yaw (degrees; the mesh's front, -z, toward +x, as the camera
// turns), scaled, moved to its place and tinted (its color multiplies
// the mesh's), then seen through the camera and faded into fog. The set
// may give off light (glow, linear r g b) times each instance's color,
// added after the lighting and before the fog: neon of many colors from
// one set. A set may instead give each instance a full transform
// (vs_full): scaled along the mesh's axes, turned by a quaternion
// (normalized here; 0 0 0 0 hides the instance), then moved, as glTF's
// nodes are. The set's surface (lib/shade.wgsl, appended) lights every
// instance alike; a translucent set is blended, its instances unsorted.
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

struct InstanceIn {
    @location(5) place: vec3<f32>,
    @location(6) yaw: f32,
    @location(7) scale: f32,
    @location(8) tint: vec3<f32>,
};

struct FullIn {
    @location(5) place: vec3<f32>,
    @location(6) turn: vec4<f32>,
    @location(7) scale: vec3<f32>,
    @location(8) tint: vec3<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) layer: u32,
    @location(4) world: vec3<f32>,
    @location(6) tangent: vec4<f32>,
    @location(5) glow: vec3<f32>,
};

// v turned by yaw degrees about the vertical axis.
fn turned(v: vec3<f32>, yaw: f32) -> vec3<f32> {
    let c = cos(radians(yaw));
    let s = sin(radians(yaw));
    return vec3<f32>(v.x * c - v.z * s, v.y, v.x * s + v.z * c);
}

@vertex
fn vs_main(v: VertexIn, i: InstanceIn) -> VertexOut {
    let placed = i.place + i.scale * turned(v.position, i.yaw);
    var out: VertexOut;
    out.clip = camera.mvp * vec4<f32>(placed, 1.0);
    out.normal = (camera.model * vec4<f32>(turned(v.normal, i.yaw), 0.0)).xyz;
    out.color = v.color * i.tint;
    out.uv = v.uv;
    out.layer = v.layer;
    out.world = (camera.model * vec4<f32>(placed, 1.0)).xyz;
    out.glow = camera.glow.rgb * i.tint;
    let tangent = turned(v.tangent.xyz, i.yaw);
    out.tangent = vec4<f32>((camera.model * vec4<f32>(tangent, 0.0)).xyz, v.tangent.w);
    return out;
}

// v turned by the unit quaternion q.
fn rotated(v: vec3<f32>, q: vec4<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

@vertex
fn vs_full(v: VertexIn, i: FullIn) -> VertexOut {
    let size = length(i.turn);
    let shown = size > 0.0;
    let q = select(vec4<f32>(0.0, 0.0, 0.0, 1.0), i.turn / size, shown);
    let scale = select(vec3<f32>(0.0), i.scale, shown);
    let placed = i.place + rotated(scale * v.position, q);
    // normals take the inverse scale, so stretched faces stay lit right
    let normal = rotated(v.normal / max(scale, vec3<f32>(1e-6)), q);
    var out: VertexOut;
    out.clip = camera.mvp * vec4<f32>(placed, 1.0);
    out.normal = (camera.model * vec4<f32>(normal, 0.0)).xyz;
    out.color = v.color * i.tint;
    out.uv = v.uv;
    out.layer = v.layer;
    out.world = (camera.model * vec4<f32>(placed, 1.0)).xyz;
    out.glow = camera.glow.rgb * i.tint;
    // tangents stretch with the mesh, unlike normals
    let tangent = rotated(scale * v.tangent.xyz, q);
    out.tangent = vec4<f32>((camera.model * vec4<f32>(tangent, 0.0)).xyz, v.tangent.w);
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    let texel = textureSample(materials, materials_sampler, v.uv, v.layer).rgb;
    let maps = mapped(v.uv, materials_sampler, v.normal, v.tangent, camera.surface);
    let base = v.color * texel * maps.base.rgb;
    let lit = shade(base, maps.normal, v.world, camera.eye.xyz, maps.surface, maps.occlusion) + v.glow * maps.glow;
    let clear = exp(-camera.fog.w * distance(v.world, camera.eye.xyz));
    return vec4<f32>(mix(camera.fog.rgb, lit, clear), camera.surface.z);
}
