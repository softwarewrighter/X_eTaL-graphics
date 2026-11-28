//! Comparing images: per-channel tolerance and a differing-pixel budget.

use crate::Rgba8;

/// How different two images may be and still match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tolerance {
    /// A pixel differs if any channel differs by more than this.
    pub channel: u8,
    /// How many differing pixels are allowed.
    pub pixels: u64,
}

impl Default for Tolerance {
    /// Exact geometry, small color noise: channel 8, no pixels.
    fn default() -> Self {
        Tolerance {
            channel: 8,
            pixels: 0,
        }
    }
}

/// The outcome of a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub size_mismatch: bool,
    /// Pixels differing beyond the channel tolerance.
    pub differing: u64,
    /// The largest channel difference anywhere.
    pub max_delta: u8,
    pub tolerance: Tolerance,
}

impl Comparison {
    pub fn passed(&self) -> bool {
        !self.size_mismatch && self.differing <= self.tolerance.pixels
    }
}

/// Compare `actual` with `expected`.
pub fn compare(expected: &Rgba8, actual: &Rgba8, tolerance: Tolerance) -> Comparison {
    let mut c = Comparison {
        size_mismatch: expected.size != actual.size,
        differing: 0,
        max_delta: 0,
        tolerance,
    };
    if c.size_mismatch {
        return c;
    }
    for (e, a) in pixels(expected).zip(pixels(actual)) {
        let d = delta(e, a);
        c.max_delta = c.max_delta.max(d);
        c.differing += u64::from(d > tolerance.channel);
    }
    c
}

/// `expected` dimmed to gray, with pixels that differ in red.
pub fn diff_image(expected: &Rgba8, actual: &Rgba8, tolerance: Tolerance) -> Rgba8 {
    let data = pixels(expected)
        .zip(pixels(actual))
        .flat_map(|(e, a)| {
            if delta(e, a) > tolerance.channel {
                [255, 0, 0, 255]
            } else {
                let gray = ((u16::from(e[0]) + u16::from(e[1]) + u16::from(e[2])) / 6) as u8;
                [gray, gray, gray, 255]
            }
        })
        .collect();
    Rgba8 {
        size: expected.size,
        data,
    }
}

fn pixels(img: &Rgba8) -> impl Iterator<Item = &[u8; 4]> {
    img.data.as_chunks::<4>().0.iter()
}

fn delta(e: &[u8; 4], a: &[u8; 4]) -> u8 {
    e.iter()
        .zip(a)
        .map(|(x, y)| x.abs_diff(*y))
        .max()
        .unwrap_or(0)
}
