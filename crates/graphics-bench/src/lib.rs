//! The benchmark lab (`xetal-gfx bench`): fixed scenes at fixed counts,
//! each run offscreen (every frame waited for, so GPU time counts) or
//! in a window through `xetal-gfx demo` (as shown, vsync off), the
//! machine and settings recorded beside the numbers as JSON (schema 1)
//! under bench/results/.

mod cases;
mod environment;
mod offscreen;
mod results;
mod run;
mod window;

pub use cases::{COUNTS, Case, ROOM_LIGHTS, Rows, cases};
pub use environment::{Environment, Setup, hostname};
pub use offscreen::offscreen;
pub use results::{BENCH_SCHEMA, BenchFile, CaseResult};
pub use run::{BenchOptions, Mode, bench};
pub use window::in_window;
