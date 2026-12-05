//! What every pass draws into: SAMPLES samples a pixel (4x
//! multisampling, so things about a pixel wide blend into their pixels
//! instead of shimmering), resolved at the end of the pass into the
//! one-sample texture that is read back, saved or presented.

mod samples;

pub use samples::{DEPTH_FORMAT, Multisampled, SAMPLES, attachment, color, multisample};
