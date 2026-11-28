//! A frame clock: frame times from successive ticks, a summary each
//! second, and one for the whole run.

use std::time::{Duration, Instant};

use graphics_metrics::FrameClock;

#[test]
fn the_first_tick_only_starts_the_clock() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    assert!(c.tick(t0).is_none());
    assert!(c.run_summary().is_none());
}

#[test]
fn a_summary_comes_once_a_second_from_that_seconds_frames() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    c.tick(t0);
    let mut reports = Vec::new();
    for i in 1..=250u32 {
        let now = t0 + Duration::from_millis(u64::from(i) * 10);
        if let Some(s) = c.tick(now) {
            reports.push(s);
        }
    }
    assert_eq!(reports.len(), 2, "after 1 s and 2 s of 10 ms frames");
    assert_eq!(reports[0].frames, 100);
    assert!((reports[0].fps - 100.0).abs() < 1e-6);
    assert_eq!(reports[1].frames, 100);
    assert_eq!(c.run_summary().unwrap().frames, 250);
}

#[test]
fn elapsed_counts_from_the_start() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    c.tick(t0 + Duration::from_millis(5));
    assert_eq!(
        c.elapsed(t0 + Duration::from_secs(3)),
        Duration::from_secs(3)
    );
}
