use graphics_post::Settings;

#[test]
fn settings_are_an_exposure_a_bloom_and_an_occlusion() {
    let s = Settings::of(&[1.5, 0.04, 0.8]).unwrap();
    assert_eq!((s.exposure, s.bloom, s.occlusion), (1.5, 0.04, 0.8));
}

#[test]
fn settings_out_of_their_ranges_are_refused_by_name() {
    let refused = |row: &[f64]| Settings::of(row).unwrap_err();
    assert_eq!(
        refused(&[1.0, 0.1]),
        "post: 2 Floats, where it takes 3 (exposure, bloom, occlusion)"
    );
    assert_eq!(
        refused(&[0.0, 0.1, 0.5]),
        "post: the exposure 0: it must be more than 0"
    );
    assert_eq!(
        refused(&[1.0, 1.5, 0.5]),
        "post: the bloom 1.5: it must be from 0 to 1"
    );
    assert_eq!(
        refused(&[1.0, 0.1, -0.5]),
        "post: the occlusion -0.5: it must be from 0 to 1"
    );
    assert!(Settings::of(&[f64::NAN, 0.1, 0.5]).is_err());
}

#[test]
fn the_bloom_has_a_level_for_each_halving_to_six() {
    use graphics_image::Size;
    use graphics_post::bloom_levels;
    assert_eq!(bloom_levels(Size::new(960, 720)), 6);
    assert_eq!(bloom_levels(Size::new(64, 64)), 6);
    assert_eq!(bloom_levels(Size::new(16, 16)), 4);
    assert_eq!(bloom_levels(Size::new(1, 1)), 1);
}
