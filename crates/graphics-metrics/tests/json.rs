//! The run report as JSON (`demo --json-metrics`, schema 1).

use std::time::{Duration, Instant};

use graphics_metrics::{FrameClock, FrameCounters, RunContext, RunReportJson};

#[test]
fn the_json_carries_the_context_and_the_numbers() {
    let t0 = Instant::now();
    let mut c = FrameClock::new(t0);
    let n = FrameCounters {
        draw_calls: 2,
        bytes_uploaded: 128,
    };
    c.tick(t0, n);
    c.tick(t0 + Duration::from_millis(10), n);
    let context = RunContext {
        scene: "cube".into(),
        backend: "metal".into(),
        adapter: "Test GPU".into(),
        driver: "KosmicKrisp".into(),
        vsync: false,
        width: 960,
        height: 720,
    };
    let json = RunReportJson::new(context, c.run_report().unwrap());
    let v: serde_json::Value = serde_json::to_value(&json).unwrap();
    assert_eq!(v["schema"], 1);
    assert_eq!(v["scene"], "cube");
    assert_eq!(v["driver"], "KosmicKrisp");
    assert_eq!(v["vsync"], false);
    assert_eq!(v["width"], 960);
    assert_eq!(v["frames"], 1);
    assert_eq!(v["draw_calls_per_frame"], 2.0);
    assert_eq!(v["bytes_uploaded_per_frame"], 128.0);
    assert!((v["fps"].as_f64().unwrap() - 100.0).abs() < 1e-6);
    for key in ["mean_ms", "p50_ms", "p99_ms", "low_1pct_fps"] {
        assert!(v[key].is_number(), "{key}");
    }
}
