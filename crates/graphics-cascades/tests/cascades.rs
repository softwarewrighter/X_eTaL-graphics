//! The sun's cascades cover the view's slices, and a point light's six
//! faces cover every direction from it.

use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3, Vec4};
use graphics_cascades::{CASCADES, Sun, cascade_of, face_of, faces, sun_cascades};

/// The walk camera's view-projection: 960x720, 60 degrees, near 0.1,
/// far 100 (graphics-camera's), at `eye` looking toward -z.
fn camera(eye: Vec3) -> Mat4 {
    let proj = perspective(60f32.to_radians(), 960.0 / 720.0, 0.1, 100.0);
    proj * look_at_mat4(eye, eye + Vec3::new(0.2, -0.1, -1.0), Vec3::Y)
}

fn sun() -> Sun {
    sun_cascades(
        camera(Vec3::new(3.0, 1.6, 9.0)),
        Vec3::new(0.4, 0.8, 0.6),
        2048,
    )
}

/// Points of the view at view depth `d`, across its width and height.
fn at_depth(vp: Mat4, d: f32) -> Vec<Vec3> {
    let inv = vp.inverse();
    let mut out = Vec::new();
    for x in [-1.0f32, -0.3, 0.4, 1.0] {
        for y in [-1.0f32, 0.0, 1.0] {
            let near = inv.project_point3(Vec3::new(x, y, 0.0));
            let far = inv.project_point3(Vec3::new(x, y, 1.0));
            let w = |p: Vec3| (vp * p.extend(1.0)).w;
            let t = (d - w(near)) / (w(far) - w(near));
            out.push(near + (far - near) * t);
        }
    }
    out
}

#[test]
fn the_splits_deepen_to_the_shadow_distance() {
    let s = sun();
    assert!(
        s.splits[0] > 0.1 && s.splits[0] < s.splits[1],
        "{:?}",
        s.splits
    );
    assert!(s.splits[1] < s.splits[2], "{:?}", s.splits);
    assert!((s.splits[CASCADES - 1] - graphics_cascades::SHADOW_DISTANCE).abs() < 1e-3);
}

#[test]
fn each_cascade_sees_the_whole_slice_of_the_view_it_shades() {
    let vp = camera(Vec3::new(3.0, 1.6, 9.0));
    let s = sun();
    let mut from = 0.1001;
    for (k, &to) in s.splits.iter().enumerate() {
        for d in [from, (from + to) / 2.0, to * 0.999] {
            for p in at_depth(vp, d) {
                let c = s.matrices[k] * p.extend(1.0);
                assert!(
                    c.x.abs() <= 1.0 && c.y.abs() <= 1.0,
                    "cascade {k} misses {p} at {d}: {c}"
                );
                assert!(
                    (0.0..=1.0).contains(&c.z),
                    "cascade {k}: {p} at depth {}",
                    c.z
                );
                assert_eq!(cascade_of(&s.splits, d), Some(k));
            }
        }
        from = to;
    }
    assert_eq!(cascade_of(&s.splits, s.splits[CASCADES - 1] + 1.0), None);
}

#[test]
fn what_is_toward_the_sun_casts_onto_what_is_away() {
    let s = sun();
    let ground = Vec3::new(3.0, 0.0, 5.0);
    let above = ground + Vec3::new(0.4, 0.8, 0.6).normalize() * 3.0;
    let z = |p: Vec3| (s.matrices[0] * p.extend(1.0)).z;
    let xy = |p: Vec3| (s.matrices[0] * p.extend(1.0)).truncate().truncate();
    assert!(z(above) < z(ground), "nearer the sun is nearer in the map");
    assert!(
        (xy(above) - xy(ground)).length() < 1e-4,
        "one texel of the map"
    );
}

#[test]
fn a_cascade_moves_in_whole_texels_so_shadow_edges_hold_still() {
    for x in [3.0f32, 3.013, 3.4, 7.77] {
        let s = sun_cascades(
            camera(Vec3::new(x, 1.6, 9.0)),
            Vec3::new(0.4, 0.8, 0.6),
            2048,
        );
        for m in s.matrices {
            let o = m * Vec4::new(0.0, 0.0, 0.0, 1.0);
            for c in [o.x, o.y] {
                let texels = c * 1024.0;
                assert!((texels - texels.round()).abs() < 2e-2, "{texels}");
            }
        }
    }
}

#[test]
fn a_point_lights_faces_cover_every_direction() {
    let light = Vec3::new(5.0, 1.0, -2.0);
    let faces = faces(light, 6.0);
    for d in [
        Vec3::new(1.0, 0.2, -0.3),
        Vec3::new(-1.0, 0.9, 0.9),
        Vec3::new(0.1, 1.0, 0.0),
        Vec3::new(0.3, -1.0, 0.7),
        Vec3::new(-0.6, 0.2, 1.0),
        Vec3::new(0.99, -0.2, -1.0),
    ] {
        let p = light + d.normalize() * 3.0;
        let f = face_of(p - light);
        let c = faces[f] * p.extend(1.0);
        let n = c.truncate() / c.w;
        assert!(
            c.w > 0.0 && n.x.abs() <= 1.0 && n.y.abs() <= 1.0,
            "face {f} misses {d}: {n}"
        );
        assert!((0.0..=1.0).contains(&n.z), "face {f}: depth {}", n.z);
        let farther = light + d.normalize() * 5.0;
        let c2 = faces[f] * farther.extend(1.0);
        assert!(c2.z / c2.w > n.z, "farther is deeper");
    }
}
