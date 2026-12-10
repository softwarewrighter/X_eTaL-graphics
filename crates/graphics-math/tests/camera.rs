//! Projection, view and model matrices (right-handed, wgpu depth 0..1).

use glam::{Mat4, Vec3, Vec4};
use graphics_math::{cube_model, look_at, mvp, perspective};

fn project(m: Mat4, p: Vec3) -> Vec3 {
    let c: Vec4 = m * p.extend(1.0);
    c.truncate() / c.w
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn perspective_maps_near_to_depth_0_and_far_to_depth_1() {
    let p = perspective(60.0, 1.5, 0.1, 100.0);
    assert!(close(project(p, Vec3::new(0.0, 0.0, -0.1)).z, 0.0));
    assert!(close(project(p, Vec3::new(0.0, 0.0, -100.0)).z, 1.0));
}

#[test]
fn perspective_divides_the_vertical_field_by_the_aspect_horizontally() {
    let p = perspective(90.0, 2.0, 0.1, 100.0);
    let top = project(p, Vec3::new(0.0, 1.0, -1.0));
    let right = project(p, Vec3::new(2.0, 0.0, -1.0));
    assert!(close(top.y, 1.0), "{top}");
    assert!(close(right.x, 1.0), "{right}");
}

#[test]
fn look_at_puts_the_eye_at_the_origin_looking_down_minus_z() {
    let v = look_at(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
    assert!((v * Vec4::new(0.0, 0.0, 5.0, 1.0)).truncate().length() < 1e-5);
    let target = (v * Vec4::new(0.0, 0.0, 0.0, 1.0)).truncate();
    assert!(close(target.z, -5.0) && close(target.x, 0.0) && close(target.y, 0.0));
}

#[test]
fn the_cube_model_is_a_rotation_preserving_lengths() {
    let m = cube_model(37.0);
    for v in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(1.0, 1.0, 1.0)] {
        let r = m.transform_vector3(v);
        assert!(close(r.length(), v.length()), "{v} -> {r}");
    }
}

#[test]
fn the_cube_model_at_zero_degrees_is_the_identity() {
    assert!(cube_model(0.0).abs_diff_eq(Mat4::IDENTITY, 1e-6));
}

#[test]
fn the_cube_model_turns_about_y_by_the_angle() {
    let r = cube_model(90.0).transform_vector3(Vec3::Y);
    assert!(r.y > 0.85, "the y axis stays mostly up: {r}");
}

#[test]
fn mvp_keeps_the_cube_in_front_of_the_camera_and_inside_the_view() {
    let m = mvp(30.0, 4.0 / 3.0);
    for x in [-0.5, 0.5] {
        for y in [-0.5, 0.5] {
            for z in [-0.5, 0.5] {
                let p = project(m, Vec3::new(x, y, z));
                assert!(p.x.abs() < 1.0 && p.y.abs() < 1.0, "{p}");
                assert!((0.0..1.0).contains(&p.z), "{p}");
            }
        }
    }
}

#[test]
fn first_person_uniforms_carry_the_eye_and_the_billboard_axes_and_fog_is_opt_in() {
    use graphics_math::FirstPerson;
    let c = FirstPerson::new(Vec3::new(1.0, 1.6, 2.0), 90.0, 20.0);
    let u = c.uniforms(1.5);
    assert_eq!(u.eye, [1.0, 1.6, 2.0, 1.0]);
    let right = c.right();
    assert_eq!(u.right, [right.x, right.y, right.z, 0.0]);
    assert_eq!(u.up, [0.0, 1.0, 0.0, 0.0], "sprites stand upright");
    assert_eq!(u.fog[3], 0.0, "no fog unless asked");
    let fogged = u.with_fog([0.1, 0.2, 0.3], 0.15);
    assert_eq!(fogged.fog, [0.1, 0.2, 0.3, 0.15]);
    assert_eq!(graphics_math::CameraUniforms::cube(10.0, 1.0).fog[3], 0.0);
}

#[test]
fn glow_rides_with_the_camera_and_starts_at_none() {
    let u = graphics_math::CameraUniforms::cube(0.0, 1.0);
    assert_eq!(u.glow, [0.0; 4]);
    let s = graphics_math::Surface {
        glow: [1.0, 0.5, 0.25],
        ..Default::default()
    };
    assert_eq!(u.with_surface(&s).glow, [1.0, 0.5, 0.25, 0.0]);
}
