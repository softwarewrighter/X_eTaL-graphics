//! Image sizes as users write them: WxH.

use graphics_image::Size;

#[test]
fn wxh_parses() {
    assert_eq!("640x480".parse::<Size>(), Ok(Size::new(640, 480)));
}

#[test]
fn size_prints_as_wxh() {
    assert_eq!(Size::new(64, 32).to_string(), "64x32");
}

#[test]
fn malformed_sizes_are_rejected_with_the_form() {
    for bad in ["", "640", "640x", "x480", "axb", "640x480x2", "-1x4"] {
        let err = bad.parse::<Size>().unwrap_err();
        assert_eq!(
            err,
            format!("bad size '{bad}' (expected WxH, e.g. 640x480)"),
            "{bad}"
        );
    }
}

#[test]
fn zero_and_huge_sizes_are_rejected() {
    assert!("0x480".parse::<Size>().is_err());
    assert!("640x0".parse::<Size>().is_err());
    assert_eq!(
        "16385x16".parse::<Size>().unwrap_err(),
        "size 16385x16 is outside 1x1 to 16384x16384"
    );
}
