//! Skins: weights made whole, joint matrices from a pose's worlds, and
//! vertices skinned on the CPU (the reference the GPU pass is held to).

use glam::{Mat4, Quat, Vec3};
use graphics_math::Vertex;
use graphics_skin::{Influence, Skin, skinned};

fn vertex(position: [f32; 3], normal: [f32; 3]) -> Vertex {
    Vertex {
        position,
        normal,
        color: [1.0, 0.5, 0.25],
        uv: [0.5, 0.25],
        layer: 3,
        tangent: [1.0, 0.0, 0.0, -1.0],
    }
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    Vec3::from(a).distance(Vec3::from(b)) < 1e-5
}

#[test]
fn weights_are_made_whole_and_unweighted_joints_dropped() {
    let i = Influence::new([3, 7, 9, 2], [2.0, 2.0, 0.0, 0.0]).unwrap();
    assert_eq!(i.weights, [0.5, 0.5, 0.0, 0.0]);
    assert_eq!(i.joints, [3, 7, 0, 0]);
    assert_eq!(
        Influence::new([0; 4], [0.0; 4]).unwrap_err(),
        "weights 0 0 0 0: a vertex needs a positive weight"
    );
    assert!(Influence::new([0; 4], [1.0, -0.5, 0.0, 0.0]).is_err());
    assert!(Influence::new([0; 4], [f32::NAN, 1.0, 0.0, 0.0]).is_err());
}

#[test]
fn a_joint_matrix_is_its_world_times_its_inverse_bind() {
    // joint 0 is node 2, bound where node 2 stood at rest (x = 1)
    let bind = Mat4::from_translation(Vec3::X);
    let skin = Skin::new(vec![2], vec![bind.inverse()]).unwrap();
    let world = [
        Mat4::IDENTITY,
        Mat4::IDENTITY,
        Mat4::from_translation(Vec3::new(1.0, 5.0, 0.0)),
    ];
    let m = skin.matrices(&world).unwrap();
    // the joint moved 5 up from where it was bound: so does the skin
    assert!(m[0].abs_diff_eq(Mat4::from_translation(5.0 * Vec3::Y), 1e-6));
    assert_eq!(
        skin.matrices(&world[..2]).unwrap_err(),
        "skin: joint 1 is node 3 of a tree of 2"
    );
    assert_eq!(
        Skin::new(vec![0, 1], vec![Mat4::IDENTITY]).unwrap_err(),
        "skin: 2 joints but 1 inverse bind matrices (one a joint)"
    );
    assert!(Skin::new(vec![], vec![]).is_err());
}

#[test]
fn a_vertex_follows_its_joints_blended() {
    let turned = Mat4::from_quat(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2));
    let moved = Mat4::from_translation(Vec3::new(0.0, 0.0, 2.0));
    let rest = [vertex([1.0, 0.0, 0.0], [1.0, 0.0, 0.0])];
    // all on the turned joint: x goes to y, the normal and tangent too
    let all = Influence::new([1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]).unwrap();
    let v = skinned(&rest, &[all], &[moved, turned])[0];
    assert!(near(v.position, [0.0, 1.0, 0.0]), "{:?}", v.position);
    assert!(near(v.normal, [0.0, 1.0, 0.0]), "{:?}", v.normal);
    assert!(near(v.tangent[..3].try_into().unwrap(), [0.0, 1.0, 0.0]));
    assert_eq!(v.tangent[3], -1.0);
    // what skinning leaves alone
    assert_eq!((v.color, v.uv, v.layer), (rest[0].color, rest[0].uv, 3));
    // half and half: halfway along each joint's motion
    let half = Influence::new([0, 1, 0, 0], [0.5, 0.5, 0.0, 0.0]).unwrap();
    let v = skinned(&rest, &[half], &[moved, turned])[0];
    assert!(near(v.position, [0.5, 0.5, 1.0]), "{:?}", v.position);
}

#[test]
fn normals_stay_square_to_a_stretched_surface() {
    // stretched 4 times along x: a slope's normal leans toward x less
    let stretch = Mat4::from_scale(Vec3::new(4.0, 1.0, 1.0));
    let n = Vec3::new(1.0, 1.0, 0.0).normalize();
    let rest = [vertex([0.0; 3], n.into())];
    let one = Influence::new([0; 4], [1.0, 0.0, 0.0, 0.0]).unwrap();
    let v = skinned(&rest, &[one], &[stretch])[0];
    let expected = Vec3::new(0.25, 1.0, 0.0).normalize();
    assert!(near(v.normal, expected.into()), "{:?}", v.normal);
    // a mirror keeps normals pointing out
    let mirror = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let v = skinned(&rest, &[one], &[mirror])[0];
    assert!(near(v.normal, Vec3::new(-1.0, 1.0, 0.0).normalize().into()));
}

#[test]
fn a_skin_checks_its_meshes_joints() {
    let skin = Skin::new(vec![0, 1], vec![Mat4::IDENTITY; 2]).unwrap();
    let fine = Influence::new([1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]).unwrap();
    assert!(skin.check(&[fine]).is_ok());
    let past = Influence::new([0, 2, 0, 0], [0.5, 0.5, 0.0, 0.0]).unwrap();
    assert_eq!(
        skin.check(&[fine, past]).unwrap_err(),
        "vertex 2 is weighted to joint 3 of a skin of 2"
    );
}
