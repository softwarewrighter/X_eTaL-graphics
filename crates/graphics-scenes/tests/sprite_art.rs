//! The sprites' art: original pictures drawn in code, with transparent
//! backgrounds, standing on the bottom row.

use graphics_image::Size;
use graphics_math::SpriteKind;
use graphics_scenes::{SPRITE_KINDS, sprite_image, sprite_size};

fn alpha(img: &graphics_image::Rgba8, x: u32, y: u32) -> u8 {
    img.data[((y * img.size.width + x) * 4 + 3) as usize]
}

#[test]
fn every_sprite_is_a_shape_on_a_clear_background_standing_on_the_floor() {
    for kind in SPRITE_KINDS {
        let img = sprite_image(kind, 64);
        assert_eq!(img.size, Size::new(64, 64));
        assert_eq!(alpha(&img, 0, 0), 0, "{kind:?}: corner not clear");
        assert_eq!(alpha(&img, 63, 0), 0, "{kind:?}");
        assert!(
            (0..64).any(|x| alpha(&img, x, 63) == 255),
            "{kind:?}: floating"
        );
        assert!(
            img.data.chunks(4).all(|p| p[3] == 0 || p[3] == 255),
            "{kind:?}: alpha is cut-out"
        );
        assert_eq!(img, sprite_image(kind, 64), "{kind:?}: not deterministic");
        let (w, h) = sprite_size(kind);
        assert!(
            w > 0.2 && w < 2.0 && h > 0.5 && h < 2.5,
            "{kind:?}: {w} x {h} m"
        );
    }
}

#[test]
fn the_kinds_are_listed_in_layer_order_and_look_different() {
    for (i, kind) in SPRITE_KINDS.into_iter().enumerate() {
        assert_eq!(kind as usize, i);
    }
    assert_ne!(
        sprite_image(SpriteKind::Lamp, 64),
        sprite_image(SpriteKind::Barrel, 64)
    );
    assert_ne!(
        sprite_image(SpriteKind::Barrel, 64),
        sprite_image(SpriteKind::Plant, 64)
    );
}
