// How a lit surface answers the light, appended to every lit shader
// (lit.wgsl, instanced.wgsl) before lib/lights.wgsl: one sun (as strong
// as the frame's lights say), a little ambient light, and the frame's
// point lights. A plain surface
// (surface.w 0) is diffuse, as every scene was before materials; a
// material (surface.w 1: metallic, roughness, alpha in x y z) is glTF's
// metal-roughness, a GGX specular lobe over a diffuse one, with a
// constant sky reflection until image-based lighting comes.

const SUN: vec3<f32> = vec3<f32>(0.4, 0.8, 0.6);
const AMBIENT: f32 = 0.15;
const SKY: f32 = 0.3;
const PI: f32 = 3.14159265;

// What light from direction `l` (of strength 1) gives `base` with
// normal `normal`, seen from direction `v`.
fn brdf(base: vec3<f32>, normal: vec3<f32>, l: vec3<f32>, v: vec3<f32>, surface: vec4<f32>) -> vec3<f32> {
    let nl = max(dot(normal, l), 0.0);
    if surface.w == 0.0 {
        return base * nl;
    }
    let h = normalize(l + v);
    let metallic = surface.x;
    let rough = max(surface.y, 0.04);
    let nv = max(dot(normal, v), 0.0001);
    let f0 = mix(vec3<f32>(0.04), base, metallic);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - max(dot(v, h), 0.0), 5.0);
    let a2 = pow(rough, 4.0);
    let nh = max(dot(normal, h), 0.0);
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    let g = nl / (nl * (1.0 - k) + k) * nv / (nv * (1.0 - k) + k);
    let specular = a2 / (PI * d * d) * fresnel * g / (4.0 * nl * nv + 0.0001);
    let diffuse = (1.0 - fresnel) * (1.0 - metallic) * base;
    return (diffuse + PI * specular) * nl;
}

// The color of `base` at `world` with normal `n`, seen from `eye`.
fn shade(base: vec3<f32>, n: vec3<f32>, world: vec3<f32>, eye: vec3<f32>, surface: vec4<f32>) -> vec3<f32> {
    let normal = normalize(n);
    let v = normalize(eye - world);
    var ambient = AMBIENT * base;
    if surface.w != 0.0 {
        let f0 = mix(vec3<f32>(0.04), base, surface.x);
        ambient = AMBIENT * (1.0 - surface.x) * base + SKY * (1.0 - 0.5 * max(surface.y, 0.04)) * f0;
    }
    let strength = (1.0 - AMBIENT) * (1.0 - light_frame.depth.z);
    let sun = strength * brdf(base, normal, normalize(SUN), v, surface) * sun_shadow(world, normal);
    return ambient + sun + point_lights(base, normal, world, v, surface);
}
