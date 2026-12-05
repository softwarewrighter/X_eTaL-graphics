//! A run's results as JSON (schema 1): the environment, then one entry
//! a case, flat for tables.

use serde::{Deserialize, Serialize};

use graphics_metrics::Report;

use crate::{Case, Environment};

/// The bench JSON's schema; bump it when a key changes meaning.
pub const BENCH_SCHEMA: u32 = 1;

/// One case's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CaseResult {
    pub case: String,
    pub scene: String,
    /// Cubes in the field (0 for scenes without instances).
    pub count: usize,
    /// "every" or "tenth": the field's rows sent a frame.
    pub rows: String,
    pub frames: usize,
    pub fps: f64,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p99_ms: f64,
    pub low_1pct_fps: f64,
    pub draw_calls_per_frame: f64,
    pub bytes_uploaded_per_frame: f64,
}

/// A whole run: where, then what.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BenchFile {
    pub schema: u32,
    pub environment: Environment,
    pub results: Vec<CaseResult>,
}

impl CaseResult {
    pub fn new(case: &Case, report: Report) -> Self {
        let t = report.timing;
        CaseResult {
            case: case.name(),
            scene: case.scene.to_string(),
            count: case.count,
            rows: case.rows.to_string(),
            frames: t.frames,
            fps: t.fps,
            mean_ms: t.mean_ms,
            p50_ms: t.p50_ms,
            p99_ms: t.p99_ms,
            low_1pct_fps: t.low_1pct_fps,
            draw_calls_per_frame: report.draw_calls_per_frame,
            bytes_uploaded_per_frame: report.bytes_uploaded_per_frame,
        }
    }

    /// One line for the terminal.
    pub fn line(&self) -> String {
        format!(
            "{:<24} {:>8.3} ms mean {:>8.3} p50 {:>8.3} p99 {:>9.1} fps {:>10.0} B/frame",
            self.case,
            self.mean_ms,
            self.p50_ms,
            self.p99_ms,
            self.fps,
            self.bytes_uploaded_per_frame
        )
    }
}
