//! GPU readback rows are padded to 256 bytes; images are not.

use graphics_image::{Size, padded_row_bytes, unpad_rows};

#[test]
fn rows_pad_to_256_bytes() {
    assert_eq!(padded_row_bytes(1), 256);
    assert_eq!(padded_row_bytes(64), 256);
    assert_eq!(padded_row_bytes(65), 512);
    assert_eq!(padded_row_bytes(100), 512);
}

#[test]
fn unpadding_drops_each_rows_tail() {
    let size = Size::new(2, 2);
    let padded = padded_row_bytes(2) as usize;
    let mut data = vec![0xEE; padded * 2];
    data[..8].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    data[padded..padded + 8].copy_from_slice(&[9, 10, 11, 12, 13, 14, 15, 16]);
    assert_eq!(unpad_rows(&data, size), (1..=16).collect::<Vec<u8>>());
}

#[test]
fn bgra_pixels_swap_to_rgba() {
    let mut px = vec![1, 2, 3, 4, 10, 20, 30, 40];
    graphics_image::bgra_to_rgba(&mut px);
    assert_eq!(px, [3, 2, 1, 4, 30, 20, 10, 40]);
}
