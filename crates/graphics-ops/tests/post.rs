//! Frames finished through the operations: spheres lit by a sky all
//! around them (image-based lighting), a glow's bloom, exposure, ambient
//! occlusion where a box meets the floor, no light from all around at
//! night; and the errors.

mod common;

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use common::graphics;
use graphics_image::{Golden, Rgba8, Tolerance};
use graphics_math::cube_mesh;
use graphics_ops::Graphics;

/// The rooms' sky: zenith, horizon, ground.
const SKY: [f64; 9] = [0.12, 0.25, 0.6, 0.6, 0.7, 0.82, 0.3, 0.27, 0.24];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

fn check(g: &Graphics, name: &str, img: &Rgba8) {
    let bless = std::env::var("XETAL_GFX_BLESS").is_ok_and(|v| v == "1");
    let golden = Golden::new(
        root().join("tests/golden"),
        root().join("work/golden"),
        bless,
    );
    let tolerance = Tolerance {
        channel: 8,
        pixels: img.size.pixels() / 200,
    };
    golden
        .check(name, g.backend(), img, tolerance)
        .unwrap_or_else(|e| panic!("{e}"));
}

fn vertex(p: [f64; 3], n: [f64; 3]) -> Vec<f64> {
    [&p[..], &n, &[1.0, 1.0, 1.0, 0.0, 0.0, 0.0]].concat()
}

/// A white sphere of radius 0.5 at the origin.
fn sphere(g: &mut Graphics) -> i64 {
    let (rings, segments) = (16, 32);
    let mut floats = Vec::new();
    for i in 0..=rings {
        let theta = PI * i as f64 / rings as f64;
        for j in 0..=segments {
            let phi = 2.0 * PI * j as f64 / segments as f64;
            let n = [
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            ];
            floats.extend(vertex(n.map(|c| 0.5 * c), n));
        }
    }
    let mut indices = Vec::new();
    for i in 0..rings {
        for j in 0..segments {
            let a = i * (segments + 1) + j;
            let b = a + segments + 1;
            indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    g.mesh_create(&floats, &indices).unwrap()
}

fn cube(g: &mut Graphics) -> i64 {
    let (vertices, indices) = cube_mesh();
    let floats: Vec<f64> = vertices
        .iter()
        .flat_map(|v| vertex(v.position.map(f64::from), v.normal.map(f64::from)))
        .collect();
    let indices: Vec<i64> = indices.iter().map(|&i| i64::from(i)).collect();
    g.mesh_create(&floats, &indices).unwrap()
}

/// One full-transform row: at `at`, unturned, scaled `size`, `color`.
fn row(at: [f64; 3], size: [f64; 3], color: [f64; 3]) -> Vec<f64> {
    [&at[..], &[0.0, 0.0, 0.0, 1.0], &size, &color].concat()
}

/// `items` seen from `eye`, 320 by 240, finished by `post` (if any).
fn draw(g: &mut Graphics, items: &[i64], eye: &[f64], post: Option<[f64; 3]>) -> Rgba8 {
    let camera = g.camera_create().unwrap();
    g.camera_first_person(camera, eye).unwrap();
    let target = g.target_create(320, 240).unwrap();
    if let Some(post) = post {
        g.target_post(target, &post).unwrap();
    }
    g.scene_render(target, camera, items).unwrap();
    g.target_read(target).unwrap()
}

/// The sum of r g b at `x` `y`.
fn light(img: &Rgba8, (x, y): (u32, u32)) -> i32 {
    let at = ((y * img.size.width + x) * 4) as usize;
    img.data[at..at + 3].iter().map(|&c| i32::from(c)).sum()
}

#[test]
fn spheres_lit_by_the_sky_reflect_it_by_their_roughness() {
    let Some(mut g) = graphics() else { return };
    let ball = sphere(&mut g);
    let mut items = Vec::new();
    for (r, roughness) in [0.05, 0.3, 0.6, 0.95].into_iter().enumerate() {
        for (m, metallic) in [0.0, 0.5, 1.0].into_iter().enumerate() {
            let at = [1.2 * (m as f64 - 1.0), 1.8 - 1.2 * r as f64, 0.0];
            let set = g
                .transforms_create(ball, &row(at, [1.0; 3], [0.95, 0.95, 0.95]))
                .unwrap();
            g.material_set(set, &[metallic, roughness]).unwrap();
            items.push(set);
        }
    }
    let mut stage = g.staging();
    let sky = stage.sky(&SKY).unwrap();
    let lit = stage.lights(&[]).unwrap();
    stage.skylight(lit, sky).unwrap();
    stage.ambient(lit, 1.0).unwrap();
    items.extend([sky, lit]);
    let img = draw(
        &mut g,
        &items,
        &[0.0, 0.0, 5.5, 0.0, 0.0],
        Some([1.0, 0.0, 0.0]),
    );
    check(&g, "materials-sky", &img);
    // a smooth metal sphere's top reflects the zenith's blue; its
    // bottom, the ground's brown
    let (top, bottom) = ((198, 50), (198, 72));
    let at = |p: (u32, u32)| {
        let i = ((p.1 * img.size.width + p.0) * 4) as usize;
        [img.data[i], img.data[i + 1], img.data[i + 2]].map(i32::from)
    };
    assert!(at(top)[2] > at(top)[0], "top {:?}", at(top));
    assert!(at(bottom)[0] > at(bottom)[2], "bottom {:?}", at(bottom));
}

/// A sphere glowing far brighter than white, on black, unlit.
fn glowing(g: &mut Graphics) -> Vec<i64> {
    let ball = sphere(g);
    let set = g
        .transforms_create(ball, &row([0.0; 3], [0.6; 3], [1.0; 3]))
        .unwrap();
    g.glow_set(set, &[6.0, 3.0, 1.2]).unwrap();
    let mut stage = g.staging();
    let lit = stage.lights(&[]).unwrap();
    stage.sun(lit, 0.0).unwrap();
    stage.ambient(lit, 0.0).unwrap();
    vec![set, lit]
}

#[test]
fn bloom_spreads_a_bright_glow_into_a_halo() {
    let Some(mut g) = graphics() else { return };
    let items = glowing(&mut g);
    let eye = [0.0, 0.0, 3.0, 0.0, 0.0];
    let plain = draw(&mut g, &items, &eye, Some([1.0, 0.0, 0.0]));
    let bloomed = draw(&mut g, &items, &eye, Some([1.0, 0.15, 0.0]));
    check(&g, "post-bloom", &bloomed);
    // beside the sphere: the background without bloom, lit by the halo
    // with it, the halo fading farther out
    let (beside, farther) = ((190, 120), (220, 120));
    let (was, halo) = (light(&plain, beside), light(&bloomed, beside));
    assert!(halo > was + 30, "beside: {was} unbloomed, {halo} bloomed");
    assert!(light(&bloomed, farther) < halo);
    assert!(light(&plain, farther) <= light(&bloomed, farther));
}

#[test]
fn exposure_scales_the_light_before_it_is_tonemapped() {
    let Some(mut g) = graphics() else { return };
    let ball = sphere(&mut g);
    let set = g
        .transforms_create(ball, &row([0.0; 3], [1.0; 3], [0.5; 3]))
        .unwrap();
    let eye = [0.0, 0.0, 3.0, 0.0, 0.0];
    let center = (160, 120);
    let seen = |g: &mut Graphics, exposure| {
        light(&draw(g, &[set], &eye, Some([exposure, 0.0, 0.0])), center)
    };
    let (dim, as_lit, bright) = (seen(&mut g, 0.5), seen(&mut g, 1.0), seen(&mut g, 2.0));
    assert!(dim < as_lit && as_lit < bright, "{dim} {as_lit} {bright}");
    // tonemapped: never past white, however bright
    let blinding = seen(&mut g, 50.0);
    assert!(blinding <= 3 * 255 && blinding > bright);
}

#[test]
fn ambient_occlusion_darkens_where_a_box_meets_the_floor() {
    let Some(mut g) = graphics() else { return };
    let cube = cube(&mut g);
    let floor = g
        .transforms_create(cube, &row([0.0, -0.05, 0.0], [8.0, 0.1, 8.0], [0.8; 3]))
        .unwrap();
    let block = g
        .transforms_create(cube, &row([0.0, 0.5, 0.0], [1.0; 3], [0.8; 3]))
        .unwrap();
    let eye = [0.0, 1.6, 3.0, 0.0, -25.0];
    let open = draw(&mut g, &[floor, block], &eye, Some([1.0, 0.0, 0.0]));
    let occluded = draw(&mut g, &[floor, block], &eye, Some([1.0, 0.0, 1.0]));
    let darker: Vec<i32> = open
        .data
        .chunks(4)
        .zip(occluded.data.chunks(4))
        .map(|(a, b)| (0..3).map(|k| i32::from(a[k]) - i32::from(b[k])).sum())
        .collect();
    let most = darker.iter().copied().max().unwrap();
    let darkened = darker.iter().filter(|&&d| d > 15).count();
    assert!(most > 40, "the corner darkened by {most} at most");
    assert!(
        darkened > 200 && darkened < open.data.len() / 4 / 5,
        "{darkened} pixels darkened"
    );
    assert!(darker.iter().all(|&d| d >= -3), "occlusion only darkens");
}

#[test]
fn with_no_light_from_all_around_the_night_side_is_black() {
    let Some(mut g) = graphics() else { return };
    let ball = sphere(&mut g);
    let set = g
        .transforms_create(ball, &row([0.0; 3], [1.0; 3], [0.8; 3]))
        .unwrap();
    let mut stage = g.staging();
    let lit = stage.lights(&[]).unwrap();
    stage.sun(lit, 0.0).unwrap();
    let eye = [0.0, 0.0, 3.0, 0.0, 0.0];
    let dusk = light(&draw(&mut g, &[set, lit], &eye, None), (160, 120));
    g.staging().ambient(lit, 0.0).unwrap();
    let night = light(&draw(&mut g, &[set, lit], &eye, None), (160, 120));
    assert!(dusk > 60 && night == 0, "dusk {dusk}, night {night}");
}

#[test]
fn bad_settings_ambients_and_skies_are_errors_with_messages() {
    let Some(mut g) = graphics() else { return };
    let target = g.target_create(16, 16).unwrap();
    assert_eq!(
        g.target_post(target, &[1.0, 0.1]).unwrap_err(),
        "post: 2 Floats, where it takes 3 (exposure, bloom, occlusion)"
    );
    assert_eq!(
        g.target_post(target, &[1.0, 2.0, 0.0]).unwrap_err(),
        "post: the bloom 2: it must be from 0 to 1"
    );
    let camera = g.camera_create().unwrap();
    assert!(g.target_post(camera, &[1.0, 0.0, 0.0]).is_err());
    assert_eq!(g.target_post(target, &[1.0, 0.0, 0.0]), Ok(target));
    let mut stage = g.staging();
    let lit = stage.lights(&[]).unwrap();
    assert_eq!(
        stage.ambient(lit, -1.0).unwrap_err(),
        "ambient: -1: it must not be negative"
    );
    assert!(stage.skylight(lit, lit).is_err());
    assert_eq!(stage.skylight(lit, 0), Ok(lit));
}
