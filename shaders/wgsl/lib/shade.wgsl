// How a lit surface answers the light, appended to every lit shader
// (lit.wgsl, instanced.wgsl): one sun and a little ambient light. A
// plain surface (surface.w 0) is diffuse, as every scene was before
// materials; a material (surface.w 1: metallic, roughness, alpha in
// x y z) is glTF's metal-roughness, a GGX specular lobe over a diffuse
// one, with a constant sky reflection until image-based lighting comes.

const SUN: vec3<f32> = vec3<f32>(0.4, 0.8, 0.6);
const AMBIENT: f32 = 0.15;
const SKY: f32 = 0.3;
const PI: f32 = 3.14159265;

// The color of `base` at `world` with normal `n`, seen from `eye`.
fn shade(base: vec3<f32>, n: vec3<f32>, world: vec3<f32>, eye: vec3<f32>, surface: vec4<f32>) -> vec3<f32> {
    let normal = normalize(n);
    let l = normalize(SUN);
    let nl = max(dot(normal, l), 0.0);
    if surface.w == 0.0 {
        return base * (AMBIENT + (1.0 - AMBIENT) * nl);
    }
    let v = normalize(eye - world);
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
    let direct = (diffuse + PI * specular) * nl * (1.0 - AMBIENT);
    let ambient = AMBIENT * (1.0 - metallic) * base + SKY * (1.0 - 0.5 * rough) * f0;
    return ambient + direct;
}
