//! A case shown in a window: `xetal-gfx demo` run as a child process
//! (one window a case, vsync off), its JSON report read back.

use std::path::Path;
use std::process::Command;

use graphics_core::{Backend, Error};
use graphics_image::Size;
use graphics_wgpu::Scene;
use serde_json::Value;

use crate::{Case, CaseResult};

/// Run `case` for `seconds` in a window by `exe` (xetal-gfx) on
/// `backend`; its numbers and the window's size.
pub fn in_window(
    exe: &Path,
    backend: Backend,
    case: Case,
    seconds: f64,
) -> Result<(CaseResult, Size), Error> {
    let name = format!(
        "xetal-gfx-bench-{}-{}.json",
        std::process::id(),
        case.name()
    );
    let path = std::env::temp_dir().join(name);
    let mut command = Command::new(exe);
    command.args([
        "--backend",
        &backend.to_string(),
        "demo",
        &case.scene.to_string(),
    ]);
    command.args([
        "--vsync",
        "off",
        "--seconds",
        &seconds.to_string(),
        "--json-metrics",
    ]);
    command.arg(&path);
    if case.scene == Scene::Instancing {
        command.args([
            "--count",
            &case.count.to_string(),
            "--rows",
            &case.rows.to_string(),
        ]);
    }
    let fail = |what: String| Error::Gpu(format!("bench {} in a window: {what}", case.name()));
    let out = command.output().map_err(|e| fail(e.to_string()))?;
    if !out.status.success() {
        return Err(fail(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| fail(e.to_string()))?;
    let _ = std::fs::remove_file(&path);
    let report: Value = serde_json::from_str(&text).map_err(|e| fail(e.to_string()))?;
    from_report(&case, &report).ok_or_else(|| fail(format!("an unexpected report: {text}")))
}

/// A case's numbers from the demo's JSON report (graphics-metrics
/// RunReportJson, schema 1), and the window's size.
fn from_report(case: &Case, v: &Value) -> Option<(CaseResult, Size)> {
    let num = |key: &str| v.get(key).and_then(Value::as_f64);
    let size = Size::new(num("width")? as u32, num("height")? as u32);
    let result = CaseResult {
        case: case.name(),
        scene: case.scene.to_string(),
        count: case.count,
        rows: case.rows.to_string(),
        frames: num("frames")? as usize,
        fps: num("fps")?,
        mean_ms: num("mean_ms")?,
        p50_ms: num("p50_ms")?,
        p99_ms: num("p99_ms")?,
        low_1pct_fps: num("low_1pct_fps")?,
        draw_calls_per_frame: num("draw_calls_per_frame")?,
        bytes_uploaded_per_frame: num("bytes_uploaded_per_frame")?,
    };
    Some((result, size))
}
