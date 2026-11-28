//! Image sizes, written WxH.

use std::fmt;
use std::str::FromStr;

/// The largest edge we render (the G2 texture limit).
pub const MAX_EDGE: u32 = 16384;

/// A width and height in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub const fn new(width: u32, height: u32) -> Self {
        Size { width, height }
    }

    /// Pixels in the image.
    pub fn pixels(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

impl FromStr for Size {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || format!("bad size '{s}' (expected WxH, e.g. 640x480)");
        let (w, h) = s.split_once('x').ok_or_else(bad)?;
        let edge = |t: &str| t.parse::<u32>().map_err(|_| bad());
        let size = Size::new(edge(w)?, edge(h)?);
        let fits = |e: u32| (1..=MAX_EDGE).contains(&e);
        if fits(size.width) && fits(size.height) {
            Ok(size)
        } else {
            Err(format!(
                "size {size} is outside 1x1 to {MAX_EDGE}x{MAX_EDGE}"
            ))
        }
    }
}
