//! The run report as JSON for the bench tooling (schema 1).

use serde::Serialize;

use crate::Report;

/// The JSON schema version; bump it when a key changes meaning.
pub const SCHEMA: u32 = 1;

/// What was run, where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunContext {
    pub scene: String,
    pub backend: String,
    pub adapter: String,
    /// The adapter's driver as it names itself (empty if unreported).
    pub driver: String,
    pub vsync: bool,
    pub width: u32,
    pub height: u32,
}

/// One run: its context and its numbers, flat for easy tables.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunReportJson {
    pub schema: u32,
    pub scene: String,
    pub backend: String,
    pub adapter: String,
    /// The adapter's driver as it names itself (empty if unreported).
    pub driver: String,
    pub vsync: bool,
    pub width: u32,
    pub height: u32,
    pub frames: usize,
    pub fps: f64,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p99_ms: f64,
    pub low_1pct_fps: f64,
    pub draw_calls_per_frame: f64,
    pub bytes_uploaded_per_frame: f64,
}

impl RunReportJson {
    pub fn new(c: RunContext, r: Report) -> Self {
        let t = r.timing;
        RunReportJson {
            schema: SCHEMA,
            scene: c.scene,
            backend: c.backend,
            adapter: c.adapter,
            driver: c.driver,
            vsync: c.vsync,
            width: c.width,
            height: c.height,
            frames: t.frames,
            fps: t.fps,
            mean_ms: t.mean_ms,
            p50_ms: t.p50_ms,
            p99_ms: t.p99_ms,
            low_1pct_fps: t.low_1pct_fps,
            draw_calls_per_frame: r.draw_calls_per_frame,
            bytes_uploaded_per_frame: r.bytes_uploaded_per_frame,
        }
    }
}
