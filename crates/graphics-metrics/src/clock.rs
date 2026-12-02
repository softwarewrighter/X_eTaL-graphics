//! A frame clock: turns successive frame instants and per-frame
//! counters into a report each second and one for the whole run.

use std::time::{Duration, Instant};

use crate::{FrameCounters, FrameStats, Report};

/// Frames kept for the run report (minutes at high frame rates).
const RUN_FRAMES: usize = 100_000;
/// Frames kept for one second (enough above any refresh rate).
const SECOND_FRAMES: usize = 10_000;

/// Frame times and counter totals over a span of frames.
struct Span {
    stats: FrameStats,
    draw_calls: u64,
    bytes: u64,
}

impl Span {
    fn new(capacity: usize) -> Self {
        Span {
            stats: FrameStats::with_capacity(capacity),
            draw_calls: 0,
            bytes: 0,
        }
    }

    fn push(&mut self, frame: Duration, c: FrameCounters) {
        self.stats.push(frame);
        self.draw_calls += u64::from(c.draw_calls);
        self.bytes += c.bytes_uploaded;
    }

    fn report(&self) -> Option<Report> {
        let timing = self.stats.summary()?;
        let n = timing.frames as f64;
        Some(Report {
            timing,
            draw_calls_per_frame: self.draw_calls as f64 / n,
            bytes_uploaded_per_frame: self.bytes as f64 / n,
        })
    }
}

pub struct FrameClock {
    start: Instant,
    last: Option<Instant>,
    second_start: Instant,
    second: Span,
    run: Span,
}

impl FrameClock {
    pub fn new(start: Instant) -> Self {
        FrameClock {
            start,
            last: None,
            second_start: start,
            second: Span::new(SECOND_FRAMES),
            run: Span::new(RUN_FRAMES),
        }
    }

    /// A frame that did `counters` finished at `now`. Returns the last
    /// second's report once a second has passed since the previous one.
    /// The first tick only starts the clock.
    pub fn tick(&mut self, now: Instant, counters: FrameCounters) -> Option<Report> {
        let Some(last) = self.last.replace(now) else {
            self.second_start = now;
            return None;
        };
        let frame = now.saturating_duration_since(last);
        self.second.push(frame, counters);
        self.run.push(frame, counters);
        if now.saturating_duration_since(self.second_start) < Duration::from_secs(1) {
            return None;
        }
        let report = self.second.report();
        self.second = Span::new(SECOND_FRAMES);
        self.second_start = now;
        report
    }

    /// The report over every frame so far (times: the last 100,000).
    pub fn run_report(&self) -> Option<Report> {
        self.run.report()
    }

    /// Time since the clock was created.
    pub fn elapsed(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.start)
    }
}
