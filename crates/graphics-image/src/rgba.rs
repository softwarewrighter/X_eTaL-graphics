//! RGBA8 images and the 256-byte row padding of GPU readback.

use crate::Size;

/// wgpu's required alignment of bytes per row in buffer copies.
const ROW_ALIGNMENT: u32 = 256;

/// An image of RGBA8 pixels, rows top to bottom, no padding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rgba8 {
    pub size: Size,
    pub data: Vec<u8>,
}

impl Rgba8 {
    /// An image, if `data` holds exactly 4 bytes per pixel.
    pub fn new(size: Size, data: Vec<u8>) -> Result<Self, String> {
        let want = size.pixels() * 4;
        if data.len() as u64 == want {
            Ok(Rgba8 { size, data })
        } else {
            Err(format!(
                "{size} RGBA8 needs {want} bytes, got {}",
                data.len()
            ))
        }
    }
}

/// Bytes per row in a readback buffer for `width` RGBA8 pixels.
pub fn padded_row_bytes(width: u32) -> u32 {
    (width * 4).div_ceil(ROW_ALIGNMENT) * ROW_ALIGNMENT
}

/// The pixels of a padded readback, each row's padding dropped.
pub fn unpad_rows(padded: &[u8], size: Size) -> Vec<u8> {
    let row = size.width as usize * 4;
    let stride = padded_row_bytes(size.width) as usize;
    padded
        .chunks(stride)
        .take(size.height as usize)
        .flat_map(|r| &r[..row])
        .copied()
        .collect()
}

/// Swap BGRA pixels (common window-surface formats) to RGBA in place.
pub fn bgra_to_rgba(pixels: &mut [u8]) {
    for px in pixels.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
}
