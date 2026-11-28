//! Frame times in a ring buffer, summarized as mean, p50, p99 and the
//! 1% low frame rate.

use std::collections::VecDeque;
use std::fmt;
use std::time::Duration;

/// The most recent frame times, oldest dropped past capacity.
#[derive(Clone, Debug)]
pub struct FrameStats {
    times_ms: VecDeque<f64>,
    capacity: usize,
}

/// A summary of the frames in a FrameStats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSummary {
    pub frames: usize,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p99_ms: f64,
    /// Frames per second from the mean frame time.
    pub fps: f64,
    /// Frames per second over the slowest 1% of frames (at least one).
    pub low_1pct_fps: f64,
}

impl FrameStats {
    /// Room for `capacity` frames (at least one).
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        FrameStats {
            times_ms: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Record one frame's duration.
    pub fn push(&mut self, frame: Duration) {
        if self.times_ms.len() == self.capacity {
            self.times_ms.pop_front();
        }
        self.times_ms.push_back(frame.as_secs_f64() * 1000.0);
    }

    pub fn clear(&mut self) {
        self.times_ms.clear();
    }

    /// The summary, or None before the first frame.
    pub fn summary(&self) -> Option<FrameSummary> {
        let n = self.times_ms.len();
        if n == 0 {
            return None;
        }
        let mut sorted: Vec<f64> = self.times_ms.iter().copied().collect();
        sorted.sort_by(f64::total_cmp);
        let mean_ms = sorted.iter().sum::<f64>() / n as f64;
        let slowest = (n / 100).max(1);
        let low_ms = sorted[n - slowest..].iter().sum::<f64>() / slowest as f64;
        Some(FrameSummary {
            frames: n,
            mean_ms,
            p50_ms: nearest_rank(&sorted, 50.0),
            p99_ms: nearest_rank(&sorted, 99.0),
            fps: 1000.0 / mean_ms,
            low_1pct_fps: 1000.0 / low_ms,
        })
    }
}

/// The nearest-rank percentile of sorted values.
fn nearest_rank(sorted: &[f64], percent: f64) -> f64 {
    let rank = (percent / 100.0 * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

impl fmt::Display for FrameSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:.1} fps | mean {:.2} ms | p50 {:.2} ms | p99 {:.2} ms | 1% low {:.1} fps | {} frames",
            self.fps, self.mean_ms, self.p50_ms, self.p99_ms, self.low_1pct_fps, self.frames
        )
    }
}
