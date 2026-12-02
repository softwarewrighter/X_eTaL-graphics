//! Frame timing and rendering metrics for X_eTaL-graphics. No GPU:
//! the renderer feeds durations and counts in; everything here is
//! tested with synthetic numbers.

mod clock;
mod frames;
mod json;
mod report;

pub use clock::FrameClock;
pub use frames::{FrameStats, FrameSummary};
pub use json::{RunContext, RunReportJson, SCHEMA};
pub use report::{FrameCounters, Report};
