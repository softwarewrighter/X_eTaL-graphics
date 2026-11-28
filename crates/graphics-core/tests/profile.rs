//! Capability profile names (plan P10); classification comes in step 2.

use graphics_core::Profile;

#[test]
fn profiles_print_as_g0_to_g3_in_order() {
    let names: Vec<String> = Profile::ALL.iter().map(|p| p.to_string()).collect();
    assert_eq!(names, ["G0", "G1", "G2", "G3"]);
    assert!(Profile::G0 < Profile::G1 && Profile::G2 < Profile::G3);
}

#[test]
fn profiles_have_a_one_line_meaning() {
    assert_eq!(Profile::G1.meaning(), "portable modern");
}
