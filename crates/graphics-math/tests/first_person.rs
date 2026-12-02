//! The first-person camera: yaw 0 looks down -Z, yaw turns right
//! toward +X, pitch looks up, walking stays on the ground plane.

use glam::{Vec3, Vec4};
use graphics_math::{FirstPerson, PITCH_LIMIT_DEG, Walk};

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-4
}

fn at_origin(yaw: f32, pitch: f32) -> FirstPerson {
    FirstPerson::new(Vec3::ZERO, yaw, pitch)
}

#[test]
fn yaw_0_looks_down_minus_z_and_yaw_90_looks_down_plus_x() {
    assert!(close(at_origin(0.0, 0.0).forward(), Vec3::NEG_Z));
    assert!(close(at_origin(90.0, 0.0).forward(), Vec3::X));
    assert!(close(at_origin(0.0, 0.0).right(), Vec3::X));
}

#[test]
fn pitch_looks_up_and_is_clamped_short_of_straight_up_and_down() {
    let up = at_origin(0.0, 30.0).forward();
    assert!(up.y > 0.49 && up.y < 0.51, "{up}");
    assert_eq!(at_origin(0.0, 120.0).pitch_deg, PITCH_LIMIT_DEG);
    let mut c = at_origin(0.0, 0.0);
    c.look(0.0, -500.0);
    assert_eq!(c.pitch_deg, -PITCH_LIMIT_DEG);
}

#[test]
fn look_turns_and_yaw_stays_within_a_turn() {
    let mut c = at_origin(350.0, 0.0);
    c.look(20.0, 10.0);
    assert!((c.yaw_deg - 10.0).abs() < 1e-4, "{}", c.yaw_deg);
    assert!((c.pitch_deg - 10.0).abs() < 1e-4);
}

#[test]
fn walking_forward_ignores_pitch_and_moves_the_distance() {
    let mut c = at_origin(90.0, 60.0);
    c.walk(
        Walk {
            forward: 1.0,
            ..Walk::default()
        },
        2.0,
    );
    assert!(
        close(c.position, Vec3::new(2.0, 0.0, 0.0)),
        "{}",
        c.position
    );
}

#[test]
fn walking_diagonally_is_no_faster_and_up_moves_vertically() {
    let mut c = at_origin(0.0, 0.0);
    let diagonal = Walk {
        forward: 1.0,
        right: 1.0,
        up: 0.0,
    };
    c.walk(diagonal, 1.0);
    assert!((c.position.length() - 1.0).abs() < 1e-4, "{}", c.position);
    let mut c = at_origin(0.0, 0.0);
    c.walk(
        Walk {
            up: 1.0,
            ..Walk::default()
        },
        0.5,
    );
    assert!(close(c.position, Vec3::new(0.0, 0.5, 0.0)));
    let mut c = at_origin(0.0, 0.0);
    c.walk(Walk::default(), 3.0);
    assert_eq!(c.position, Vec3::ZERO, "standing still");
}

#[test]
fn the_view_puts_what_is_ahead_in_front_of_the_camera() {
    let c = FirstPerson::new(Vec3::new(1.0, 2.0, 3.0), 90.0, 0.0);
    let ahead = c.position + c.forward() * 5.0;
    let v: Vec4 = c.view() * ahead.extend(1.0);
    assert!(close(v.truncate(), Vec3::new(0.0, 0.0, -5.0)), "{v}");
}

#[test]
fn uniforms_project_what_is_ahead_to_the_screen_center() {
    let c = FirstPerson::default();
    let u = c.uniforms(16.0 / 9.0);
    let mvp = glam::Mat4::from_cols_array_2d(&u.mvp);
    let clip = mvp * (c.position + c.forward() * 4.0).extend(1.0);
    let ndc = clip.truncate() / clip.w;
    assert!(ndc.x.abs() < 1e-4 && ndc.y.abs() < 1e-4, "{ndc}");
    assert!(ndc.z > 0.0 && ndc.z < 1.0);
    assert_eq!(u.model, glam::Mat4::IDENTITY.to_cols_array_2d());
}
