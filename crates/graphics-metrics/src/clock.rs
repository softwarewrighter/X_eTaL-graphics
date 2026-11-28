//! A frame clock: turns successive frame instants into frame times,
//! with a summary each second and one for the whole run.

use std::time::{Duration, Instant};

use crate::{FrameStats, FrameSummary};

/// Frames kept for the run summary (minutes at high frame rates).
const RUN_FRAMES: usize = 100_000;
/// Frames kept for one second (enough above any refresh rate).
const SECOND_FRAMES: usize = 10_000;

pub struct FrameClock {
    start: Instant,
    last: Option<Instant>,
    second_start: Instant,
    second: FrameStats,
    run: FrameStats,
}

impl FrameClock {
    pub fn new(start: Instant) -> Self {
        FrameClock {
            start,
            last: None,
            second_start: start,
            second: FrameStats::with_capacity(SECOND_FRAMES),
            run: FrameStats::with_capacity(RUN_FRAMES),
        }
    }

    /// A frame finished at `now`. Returns the last second's summary
    /// once a second has passed since the previous one.
    pub fn tick(&mut self, now: Instant) -> Option<FrameSummary> {
        let Some(last) = self.last.replace(now) else {
            self.second_start = now;
            return None;
        };
        let frame = now.saturating_duration_since(last);
        self.second.push(frame);
        self.run.push(frame);
        if now.saturating_duration_since(self.second_start) < Duration::from_secs(1) {
            return None;
        }
        let summary = self.second.summary();
        self.second.clear();
        self.second_start = now;
        summary
    }

    /// The summary of every frame so far (up to the last 100,000).
    pub fn run_summary(&self) -> Option<FrameSummary> {
        self.run.summary()
    }

    /// Time since the clock was created.
    pub fn elapsed(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.start)
    }
}
