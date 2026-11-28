//! Golden files: PNG round trip, lookup, bless, failure artifacts.

use std::path::PathBuf;

use graphics_image::{Golden, Rgba8, Size, Tolerance, load_png, save_png};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xgfx-golden-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn img(px: u8) -> Rgba8 {
    Rgba8::new(Size::new(3, 2), [px, 0, 255 - px, 255].repeat(6)).unwrap()
}

#[test]
fn png_round_trips() {
    let d = dir("png");
    let p = d.join("a.png");
    save_png(&img(7), &p).unwrap();
    assert_eq!(load_png(&p).unwrap(), img(7));
}

#[test]
fn a_missing_golden_fails_and_says_how_to_bless() {
    let d = dir("missing");
    let g = Golden::new(d.join("golden"), d.join("work"), false);
    let err = g
        .check("tri", "metal", &img(1), Tolerance::default())
        .unwrap_err();
    assert!(err.contains("no golden"), "{err}");
    assert!(err.contains("XETAL_GFX_BLESS=1"), "{err}");
    assert!(d.join("work/tri.metal.actual.png").exists());
}

#[test]
fn blessing_writes_the_shared_golden_then_it_matches() {
    let d = dir("bless");
    let bless = Golden::new(d.join("golden"), d.join("work"), true);
    bless
        .check("tri", "metal", &img(1), Tolerance::default())
        .unwrap();
    assert!(d.join("golden/tri.png").exists());
    let check = Golden::new(d.join("golden"), d.join("work"), false);
    check
        .check("tri", "vulkan", &img(1), Tolerance::default())
        .unwrap();
}

#[test]
fn a_backend_golden_overrides_the_shared_one() {
    let d = dir("override");
    std::fs::create_dir_all(d.join("golden")).unwrap();
    save_png(&img(1), &d.join("golden/tri.png")).unwrap();
    save_png(&img(90), &d.join("golden/tri.gl.png")).unwrap();
    let g = Golden::new(d.join("golden"), d.join("work"), false);
    g.check("tri", "gl", &img(90), Tolerance::default())
        .unwrap();
    g.check("tri", "metal", &img(1), Tolerance::default())
        .unwrap();
    assert!(g.check("tri", "gl", &img(1), Tolerance::default()).is_err());
}

#[test]
fn a_mismatch_writes_actual_and_diff_and_reports_the_numbers() {
    let d = dir("mismatch");
    std::fs::create_dir_all(d.join("golden")).unwrap();
    save_png(&img(1), &d.join("golden/tri.png")).unwrap();
    let g = Golden::new(d.join("golden"), d.join("work"), false);
    let err = g
        .check("tri", "metal", &img(200), Tolerance::default())
        .unwrap_err();
    assert!(err.contains("6 of 6 pixels differ"), "{err}");
    assert!(d.join("work/tri.metal.actual.png").exists());
    assert!(d.join("work/tri.metal.diff.png").exists());
}
