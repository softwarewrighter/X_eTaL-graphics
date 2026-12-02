//! The procedural textures: original patterns made in code, so no
//! third-party art is needed.

use graphics_image::{Pattern, Size};

#[test]
fn every_pattern_is_opaque_at_the_requested_size_and_repeatable() {
    for p in Pattern::ALL {
        let img = p.image(64);
        assert_eq!(img.size, Size::new(64, 64), "{p:?}");
        assert!(img.data.chunks(4).all(|px| px[3] == 255), "{p:?}");
        assert_eq!(img, p.image(64), "{p:?} is not deterministic");
    }
}

#[test]
fn plain_is_white_and_the_others_have_detail_and_differ() {
    let plain = Pattern::Plain.image(8);
    assert!(plain.data.iter().all(|&b| b == 255));
    let detailed: Vec<_> = Pattern::ALL[1..].iter().map(|p| p.image(64)).collect();
    for (img, p) in detailed.iter().zip(&Pattern::ALL[1..]) {
        let first = &img.data[..4];
        assert!(img.data.chunks(4).any(|px| px != first), "{p:?} is flat");
    }
    for i in 0..detailed.len() {
        for j in i + 1..detailed.len() {
            assert_ne!(detailed[i], detailed[j]);
        }
    }
}

#[test]
fn patterns_have_names() {
    let names: Vec<_> = Pattern::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(names, ["plain", "brick", "stone", "planks", "tiles"]);
}
