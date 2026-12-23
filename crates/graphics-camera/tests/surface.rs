//! Surfaces (try-3D-modelling-engines' ask T6): glTF's metal-roughness and alpha
//! checked with messages, carried in the shaders' uniforms, and the
//! order translucent things are drawn in.

use graphics_camera::{CameraUniforms, Surface, draw_order};

#[test]
fn a_surface_starts_plain_opaque_and_dark() {
    let s = Surface::default();
    assert_eq!(
        (s.glow, s.metallic, s.roughness, s.alpha),
        ([0.0; 3], 0.0, 1.0, 1.0)
    );
    assert!(!s.shaded && !s.translucent());
    let u = CameraUniforms::cube(0.0, 1.0).with_surface(&s);
    assert_eq!((u.glow, u.surface), ([0.0; 4], [0.0, 1.0, 1.0, 0.0]));
}

#[test]
fn a_material_turns_on_metal_roughness_shading() {
    let mut s = Surface {
        glow: [1.0, 0.5, 0.25],
        ..Default::default()
    };
    s.set_material(&[0.9, 0.3, 0.55]).unwrap();
    assert!(s.shaded && s.translucent());
    let u = CameraUniforms::cube(0.0, 1.0).with_surface(&s);
    assert_eq!(u.glow, [1.0, 0.5, 0.25, 0.0]);
    assert_eq!(u.surface, [0.9, 0.3, 0.55, 1.0]);
    // alpha may be left out: opaque
    s.set_material(&[0.0, 0.5]).unwrap();
    assert_eq!((s.alpha, s.translucent()), (1.0, false));
}

#[test]
fn bad_materials_are_errors_with_messages() {
    let mut s = Surface::default();
    assert_eq!(
        s.set_material(&[0.5]).unwrap_err(),
        "material: 1 Floats, where it takes 2 or 3 (metallic roughness, then alpha; each 0 to 1)"
    );
    assert_eq!(
        s.set_material(&[0.5, 1.5, 1.0]).unwrap_err(),
        "material: 0.5 1.5 1: each must be a number from 0 to 1"
    );
    assert!(s.set_material(&[f64::NAN, 0.5]).is_err());
    assert_eq!(s, Surface::default(), "a refused material changes nothing");
}

#[test]
fn opaque_things_keep_their_order_and_translucent_ones_go_last_far_first() {
    let eye = [0.0, 0.0, 0.0];
    let things = [
        (true, [0.0, 0.0, -2.0]),  // 0: near glass
        (false, [0.0, 0.0, -9.0]), // 1: far wall
        (true, [0.0, 0.0, -5.0]),  // 2: far glass
        (false, [0.0, 0.0, -1.0]), // 3: near box
    ];
    assert_eq!(draw_order(&things, eye), [1, 3, 2, 0]);
    assert_eq!(draw_order(&[], eye), Vec::<usize>::new());
}
