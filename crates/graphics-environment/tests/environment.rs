use glam::Vec3;
use graphics_environment::{Environment, LEVELS, direction, place, sky};

const NIGHT: [[f32; 3]; 3] = [[0.1, 0.2, 0.6], [0.6, 0.7, 0.8], [0.3, 0.25, 0.2]];

fn close(a: [f32; 3], b: [f32; 3], within: f32) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= within)
}

#[test]
fn a_direction_and_its_place_on_the_map_go_both_ways() {
    for d in [
        Vec3::new(0.3, 0.5, -0.8),
        Vec3::new(-0.9, -0.1, 0.4),
        Vec3::new(0.0, 0.2, 1.0),
    ] {
        let d = d.normalize();
        let back = direction(place(d));
        assert!((back - d).length() < 1e-4, "{d} {back}");
    }
    assert!(place(Vec3::Y)[1] < 1e-4, "up is the top row");
    assert!((place(-Vec3::Y)[1] - 1.0).abs() < 1e-4, "down the bottom");
}

#[test]
fn the_sky_is_the_zenith_overhead_the_horizon_level_and_the_ground_below() {
    assert!(close(sky(&NIGHT, Vec3::Y), NIGHT[0], 1e-5));
    assert!(close(sky(&NIGHT, Vec3::X), NIGHT[1], 1e-5));
    assert!(close(sky(&NIGHT, -Vec3::Y), NIGHT[2], 1e-5));
}

#[test]
fn the_levels_halve_and_the_first_is_the_sky_itself() {
    let e = Environment::of_sky(&NIGHT);
    assert_eq!(e.levels.len(), LEVELS);
    for (k, level) in e.levels.iter().enumerate() {
        assert_eq!((level.width, level.height), (64 >> k, 32 >> k));
        assert_eq!(level.texels.len(), level.width * level.height);
    }
    let top = e.levels[0].texels[0];
    assert!(close([top[0], top[1], top[2]], NIGHT[0], 0.08), "{top:?}");
    assert_eq!((e.irradiance.width, e.irradiance.height), (32, 16));
}

#[test]
fn a_sky_of_one_color_lights_everything_with_that_color() {
    let gray = [[0.5; 3]; 3];
    let e = Environment::of_sky(&gray);
    for level in e.levels.iter().chain([&e.irradiance]) {
        for t in &level.texels {
            assert!(close([t[0], t[1], t[2]], [0.5; 3], 0.01), "{t:?}");
        }
    }
}

#[test]
fn rougher_levels_and_the_irradiance_blur_the_sky_toward_its_mean() {
    let e = Environment::of_sky(&NIGHT);
    let spread = |l: &graphics_environment::Level| {
        let top = l.texels[0][2];
        let bottom = l.texels[l.texels.len() - 1][2];
        top - bottom
    };
    let spreads: Vec<f32> = e.levels.iter().map(spread).collect();
    assert!(spreads.windows(2).all(|w| w[1] < w[0]), "{spreads:?}");
    assert!(spread(&e.irradiance) < spreads[1]);
    // facing up, a surface sees mostly the sky's blue; down, the ground
    let up = e.irradiance.texels[0];
    assert!(up[2] > up[0] && up[2] > 0.4, "{up:?}");
}
