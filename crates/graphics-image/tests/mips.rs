//! Mipmap chains: halving to 1x1, averaging in linear light.

use graphics_image::{Rgba8, Size, mip_chain, mip_chain_linear};

fn filled(size: Size, px: [u8; 4]) -> Rgba8 {
    Rgba8::new(size, px.repeat(size.pixels() as usize)).unwrap()
}

#[test]
fn a_chain_halves_each_side_down_to_1x1() {
    let sizes = |w, h| -> Vec<(u32, u32)> {
        mip_chain(&filled(Size::new(w, h), [0; 4]))
            .iter()
            .map(|m| (m.size.width, m.size.height))
            .collect()
    };
    assert_eq!(sizes(64, 64).len(), 7);
    assert_eq!(sizes(64, 64)[6], (1, 1));
    assert_eq!(sizes(8, 2), vec![(8, 2), (4, 1), (2, 1), (1, 1)]);
    assert_eq!(sizes(5, 3), vec![(5, 3), (2, 1), (1, 1)]);
}

#[test]
fn a_uniform_image_keeps_its_color_at_every_level() {
    let base = filled(Size::new(16, 16), [200, 90, 30, 255]);
    for level in mip_chain(&base) {
        assert!(level.data.chunks(4).all(|p| p == [200, 90, 30, 255]));
    }
}

#[test]
fn black_and_white_average_to_middle_gray_in_linear_light() {
    let base = Rgba8::new(
        Size::new(2, 2),
        [[0, 0, 0, 255], [255; 4], [255; 4], [0, 0, 0, 255]].concat(),
    )
    .unwrap();
    let chain = mip_chain(&base);
    assert_eq!(chain[0], base);
    // half the light is sRGB 188, not 128 (which would be too dark)
    assert_eq!(chain[1].data, vec![188, 188, 188, 255]);
}

#[test]
fn data_averages_as_it_is() {
    // a normal map's +x and -x average to straight up, not to sRGB's 188
    let base = Rgba8::new(
        Size::new(2, 1),
        [[255, 128, 128, 255], [0, 128, 128, 255]].concat(),
    )
    .unwrap();
    let chain = mip_chain_linear(&base);
    assert_eq!(chain.len(), 2);
    assert_eq!(chain[1].data, vec![128, 128, 128, 255]);
}
