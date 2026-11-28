//! A frame clock: frame times and per-frame counters from successive
//! ticks, a report each second, and one for the whole run.

use std::time::{Duration, Instant};

use graphics_metrics::{FrameClock, FrameCounters};

const ONE_DRAW: FrameCounters = FrameCounters {
    draw_calls: 1,
    bytes_uploaded: 128,
};

#[test]
fn the_first_tick_only_starts_the_clock() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    assert!(c.tick(t0, ONE_DRAW).is_none());
    assert!(c.run_report().is_none());
}

#[test]
fn a_report_comes_once_a_second_from_that_seconds_frames() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    c.tick(t0, ONE_DRAW);
    let mut reports = Vec::new();
    for i in 1..=250u32 {
        let now = t0 + Duration::from_millis(u64::from(i) * 10);
        if let Some(r) = c.tick(now, ONE_DRAW) {
            reports.push(r);
        }
    }
    assert_eq!(reports.len(), 2, "after 1 s and 2 s of 10 ms frames");
    assert_eq!(reports[0].timing.frames, 100);
    assert!((reports[0].timing.fps - 100.0).abs() < 1e-6);
    assert_eq!(reports[1].timing.frames, 100);
    assert_eq!(c.run_report().unwrap().timing.frames, 250);
}

#[test]
fn counters_are_averaged_per_frame() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    c.tick(t0, ONE_DRAW);
    c.tick(
        t0 + Duration::from_millis(10),
        FrameCounters {
            draw_calls: 1,
            bytes_uploaded: 100,
        },
    );
    c.tick(
        t0 + Duration::from_millis(20),
        FrameCounters {
            draw_calls: 3,
            bytes_uploaded: 300,
        },
    );
    let r = c.run_report().unwrap();
    assert!((r.draw_calls_per_frame - 2.0).abs() < 1e-9);
    assert!((r.bytes_uploaded_per_frame - 200.0).abs() < 1e-9);
}

#[test]
fn a_report_prints_timing_then_counters() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    c.tick(t0, ONE_DRAW);
    c.tick(t0 + Duration::from_millis(8), ONE_DRAW);
    assert_eq!(
        c.run_report().unwrap().to_string(),
        "125.0 fps | mean 8.00 ms | p50 8.00 ms | p99 8.00 ms | 1% low 125.0 fps | 1 frames \
         | 1.0 draws/frame | 128 B/frame uploaded"
    );
}

#[test]
fn elapsed_counts_from_the_start() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    c.tick(t0 + Duration::from_millis(5), ONE_DRAW);
    assert_eq!(
        c.elapsed(t0 + Duration::from_secs(3)),
        Duration::from_secs(3)
    );
}
