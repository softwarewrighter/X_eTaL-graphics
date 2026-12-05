//! Every scene pipeline draws with the same sample count as the
//! attachments it draws into.

use graphics_targets::{SAMPLES, multisample};

#[test]
fn pipelines_take_four_samples_a_pixel_into_every_one() {
    assert_eq!(SAMPLES, 4);
    let state = multisample();
    assert_eq!(state.count, SAMPLES);
    assert_eq!(state.mask, !0);
    assert!(!state.alpha_to_coverage_enabled);
}
