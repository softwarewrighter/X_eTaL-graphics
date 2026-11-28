//! Frame-time statistics over a ring buffer of recent frames.

use std::time::Duration;

use graphics_metrics::FrameStats;

fn ms(v: f64) -> Duration {
    Duration::from_secs_f64(v / 1000.0)
}

fn stats(times: &[f64]) -> FrameStats {
    let mut s = FrameStats::with_capacity(1000);
    for &t in times {
        s.push(ms(t));
    }
    s
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn empty_stats_have_no_summary() {
    assert!(FrameStats::with_capacity(8).summary().is_none());
}

#[test]
fn steady_frames_give_their_rate() {
    let s = stats(&[10.0; 100]).summary().unwrap();
    assert_eq!(s.frames, 100);
    assert!(close(s.mean_ms, 10.0));
    assert!(close(s.p50_ms, 10.0));
    assert!(close(s.p99_ms, 10.0));
    assert!(close(s.fps, 100.0));
    assert!(close(s.low_1pct_fps, 100.0));
}

#[test]
fn percentiles_use_the_nearest_rank() {
    let times: Vec<f64> = (1..=100).map(f64::from).collect();
    let s = stats(&times).summary().unwrap();
    assert!(close(s.p50_ms, 50.0), "{}", s.p50_ms);
    assert!(close(s.p99_ms, 99.0), "{}", s.p99_ms);
    assert!(close(s.mean_ms, 50.5));
}

#[test]
fn one_percent_low_is_the_rate_of_the_slowest_hundredth() {
    let mut times = vec![10.0; 198];
    times.extend([40.0, 60.0]);
    let s = stats(&times).summary().unwrap();
    assert!(close(s.low_1pct_fps, 20.0), "{}", s.low_1pct_fps);
}

#[test]
fn one_percent_low_uses_at_least_one_frame() {
    let s = stats(&[10.0, 10.0, 50.0]).summary().unwrap();
    assert!(close(s.low_1pct_fps, 20.0));
}

#[test]
fn the_ring_keeps_only_the_most_recent_frames() {
    let mut s = FrameStats::with_capacity(3);
    for t in [100.0, 1.0, 2.0, 3.0] {
        s.push(ms(t));
    }
    let sum = s.summary().unwrap();
    assert_eq!(sum.frames, 3);
    assert!(close(sum.mean_ms, 2.0));
}

#[test]
fn clear_starts_over() {
    let mut s = stats(&[5.0, 5.0]);
    s.clear();
    assert!(s.summary().is_none());
}

#[test]
fn a_summary_prints_on_one_line() {
    let s = stats(&[8.0, 8.0, 8.0, 8.0]).summary().unwrap();
    assert_eq!(
        s.to_string(),
        "125.0 fps | mean 8.00 ms | p50 8.00 ms | p99 8.00 ms | 1% low 125.0 fps | 4 frames"
    );
}
