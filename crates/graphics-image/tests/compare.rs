//! Comparing a rendered image with a golden under a tolerance.

use graphics_image::{Rgba8, Size, Tolerance, compare};

fn solid(size: Size, px: [u8; 4]) -> Rgba8 {
    Rgba8::new(size, px.repeat((size.width * size.height) as usize)).unwrap()
}

#[test]
fn an_image_matches_itself() {
    let a = solid(Size::new(4, 4), [10, 20, 30, 255]);
    let c = compare(&a, &a, Tolerance::default());
    assert!(c.passed());
    assert_eq!((c.differing, c.max_delta), (0, 0));
}

#[test]
fn small_channel_differences_are_within_tolerance() {
    let a = solid(Size::new(4, 4), [10, 20, 30, 255]);
    let b = solid(Size::new(4, 4), [12, 18, 30, 255]);
    let c = compare(
        &a,
        &b,
        Tolerance {
            channel: 2,
            pixels: 0,
        },
    );
    assert!(c.passed());
    assert_eq!(c.max_delta, 2);
}

#[test]
fn pixels_beyond_the_channel_tolerance_count_against_the_budget() {
    let a = solid(Size::new(4, 4), [0, 0, 0, 255]);
    let mut b = a.clone();
    b.data[0] = 200;
    b.data[4] = 200;
    let c = compare(
        &a,
        &b,
        Tolerance {
            channel: 8,
            pixels: 2,
        },
    );
    assert_eq!(c.differing, 2);
    assert!(c.passed());
    let c = compare(
        &a,
        &b,
        Tolerance {
            channel: 8,
            pixels: 1,
        },
    );
    assert!(!c.passed());
    assert_eq!(c.max_delta, 200);
}

#[test]
fn different_sizes_never_pass() {
    let a = solid(Size::new(4, 4), [0, 0, 0, 255]);
    let b = solid(Size::new(4, 2), [0, 0, 0, 255]);
    let c = compare(
        &a,
        &b,
        Tolerance {
            channel: 255,
            pixels: u64::MAX,
        },
    );
    assert!(!c.passed());
    assert!(c.size_mismatch);
}

#[test]
fn the_diff_image_marks_differing_pixels_red_on_a_gray_copy() {
    let a = solid(Size::new(2, 1), [100, 100, 100, 255]);
    let mut b = a.clone();
    b.data[4] = 250;
    let d = graphics_image::diff_image(
        &a,
        &b,
        Tolerance {
            channel: 8,
            pixels: 0,
        },
    );
    assert_eq!(&d.data[4..8], &[255, 0, 0, 255]);
    assert_eq!(d.data[3], 255);
    assert!(d.data[0] < 100, "unchanged pixels are dimmed");
}

#[test]
fn wrong_data_length_is_an_error() {
    assert!(Rgba8::new(Size::new(2, 2), vec![0; 15]).is_err());
}
