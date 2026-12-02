//! What a span of frames comes to: the renderer's per-frame counters
//! and the report a frame clock gives, as data and as one line of text.

use std::fmt;

use crate::FrameSummary;

/// What the renderer did in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameCounters {
    pub draw_calls: u32,
    pub bytes_uploaded: u64,
}

/// Frame timing plus the per-frame averages of the counters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    pub timing: FrameSummary,
    pub draw_calls_per_frame: f64,
    pub bytes_uploaded_per_frame: f64,
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} | {:.1} draws/frame | {:.0} B/frame uploaded",
            self.timing, self.draw_calls_per_frame, self.bytes_uploaded_per_frame
        )
    }
}
