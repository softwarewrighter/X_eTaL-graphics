//! Clustered forward shading's light lists: every light that reaches a
//! point the eye sees is in that point's cluster's list.

use glam::{Mat4, Vec3};
use graphics_clusters::{CLUSTERS, PointLight, SLICES, assign, cluster_of, slice_of};

/// A first-person view-projection: at `eye` looking down -z.
fn view_projection(eye: Vec3) -> Mat4 {
    let projection =
        glam::camera::rh::proj::directx::perspective(70f32.to_radians(), 16.0 / 9.0, 0.05, 1000.0);
    let view = glam::camera::rh::view::look_to_mat4(eye, Vec3::NEG_Z, Vec3::Y);
    projection * view
}

fn light(position: [f32; 3], radius: f32) -> PointLight {
    PointLight {
        position,
        radius,
        color: [1.0; 3],
    }
}

/// The cluster a world point falls in, as the shader finds it.
fn cluster_at(vp: Mat4, p: Vec3) -> usize {
    let clip = vp * p.extend(1.0);
    cluster_of(clip.x / clip.w, clip.y / clip.w, clip.w)
}

/// The lights cluster `k` lists.
fn listed(c: &graphics_clusters::Clustered, k: usize) -> &[u32] {
    let [offset, count] = c.ranges[k];
    &c.indices[offset as usize..(offset + count) as usize]
}

#[test]
fn slices_grow_with_depth_and_stay_in_range() {
    assert_eq!(slice_of(0.0), 0);
    assert_eq!(slice_of(0.5), 0);
    assert!(slice_of(2.0) < slice_of(8.0));
    assert_eq!(slice_of(5000.0), SLICES - 1);
}

#[test]
fn a_light_ahead_is_listed_where_it_shines_and_nowhere_behind_the_eye() {
    let vp = view_projection(Vec3::ZERO);
    let c = assign(&[light([0.0, 0.0, -6.0], 2.0)], vp);
    assert_eq!(c.ranges.len(), CLUSTERS);
    let at = cluster_at(vp, Vec3::new(0.0, 0.0, -6.0));
    assert_eq!(listed(&c, at), [0]);
    // far beside it, and far beyond it: not listed
    assert!(listed(&c, cluster_at(vp, Vec3::new(-9.0, 0.0, -10.0))).is_empty());
    assert!(listed(&c, cluster_at(vp, Vec3::new(0.0, 0.0, -40.0))).is_empty());
    let behind = assign(&[light([0.0, 0.0, 6.0], 2.0)], vp);
    assert!(behind.indices.is_empty());
}

#[test]
fn a_light_around_the_eye_reaches_every_tile_near_it() {
    let vp = view_projection(Vec3::ZERO);
    let c = assign(&[light([0.0, 0.0, 0.5], 3.0)], vp);
    for p in [[-1.0, -0.5, -1.0], [1.0, 0.5, -1.5], [0.0, 0.0, -2.0]] {
        assert_eq!(
            listed(&c, cluster_at(vp, Vec3::from_array(p))),
            [0],
            "{p:?}"
        );
    }
}

#[test]
fn every_light_that_reaches_a_seen_point_is_in_its_cluster() {
    // a fixed pseudo-random scene: 300 lights, 3,000 points
    let mut seed = 7u64;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 40) as f32 / (1u64 << 24) as f32
    };
    let eye = Vec3::new(3.0, 1.6, 4.0);
    let vp = view_projection(eye);
    let lights: Vec<PointLight> = (0..300)
        .map(|_| {
            light(
                [next() * 40.0 - 20.0, next() * 4.0, next() * 60.0 - 50.0],
                0.5 + 5.0 * next(),
            )
        })
        .collect();
    let c = assign(&lights, vp);
    let mut checked = 0;
    for _ in 0..3000 {
        let p = Vec3::new(next() * 40.0 - 20.0, next() * 4.0, next() * 60.0 - 50.0);
        let clip = vp * p.extend(1.0);
        let ndc = clip / clip.w;
        let seen = clip.w > 0.05 && ndc.x.abs() <= 1.0 && ndc.y.abs() <= 1.0 && ndc.z <= 1.0;
        if !seen {
            continue;
        }
        let list = listed(&c, cluster_at(vp, p));
        for (k, l) in lights.iter().enumerate() {
            if Vec3::from_array(l.position).distance(p) < l.radius {
                assert!(
                    list.contains(&(k as u32)),
                    "light {k} reaches {p} but is not listed"
                );
                checked += 1;
            }
        }
        assert!(
            list.windows(2).all(|w| w[0] < w[1]),
            "a list in light order"
        );
    }
    assert!(checked > 100, "only {checked} light-point pairs checked");
}

#[test]
fn rows_of_seven_floats_are_lights_and_bad_rows_are_errors() {
    let lights = PointLight::from_rows(&[1.0, 2.0, 3.0, 4.0, 0.5, 0.25, 1.0]).unwrap();
    assert_eq!(
        lights,
        [PointLight {
            position: [1.0, 2.0, 3.0],
            radius: 4.0,
            color: [0.5, 0.25, 1.0]
        }]
    );
    assert!(PointLight::from_rows(&[]).unwrap().is_empty());
    assert_eq!(
        PointLight::from_rows(&[1.0; 8]).unwrap_err(),
        "lights: 8 Floats, where it takes rows of 7 (x y z radius r g b)"
    );
    assert_eq!(
        PointLight::from_rows(&[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]).unwrap_err(),
        "lights: light 1's radius is 0: it must be more than 0"
    );
    assert_eq!(
        PointLight::from_rows(&[0.0, 0.0, 0.0, 1.0, -1.0, 1.0, 1.0]).unwrap_err(),
        "lights: light 1's color must not be negative"
    );
}
