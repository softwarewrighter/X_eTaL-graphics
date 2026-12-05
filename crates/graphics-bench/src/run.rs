//! A whole bench run: the chosen cases, offscreen or in windows, and
//! the environment they ran in.

use std::fmt;
use std::path::PathBuf;

use graphics_core::{Backend, Error};
use graphics_image::Size;
use graphics_wgpu::{FORMAT, Gpu, Renderer};

use crate::{
    BENCH_SCHEMA, BenchFile, Case, CaseResult, Environment, Setup, cases, in_window, offscreen,
};

/// Offscreen (each frame waited for) or in a window (as shown).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Offscreen,
    Window,
}

/// What `xetal-gfx bench` was asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct BenchOptions {
    pub backend: Backend,
    pub mode: Mode,
    /// Offscreen size (a window is the demo's size).
    pub size: Size,
    /// Frames measured a case offscreen.
    pub frames: u32,
    /// Seconds a case in a window.
    pub seconds: f64,
    /// Only the cases whose names contain this.
    pub only: Option<String>,
    /// "yes", "no" or "unknown".
    pub screen_shared: String,
    pub commit: String,
    /// xetal-gfx itself, which shows each case in a window.
    pub exe: PathBuf,
}

/// Run the chosen cases, calling `each` with every result as it comes.
pub fn bench(o: &BenchOptions, mut each: impl FnMut(&CaseResult)) -> Result<BenchFile, Error> {
    let only = |c: &Case| {
        o.only
            .as_ref()
            .is_none_or(|s| c.name().contains(s.as_str()))
    };
    let chosen: Vec<Case> = cases().into_iter().filter(only).collect();
    if chosen.is_empty() {
        let names: Vec<String> = cases().iter().map(Case::name).collect();
        return Err(Error::Gpu(format!(
            "no case matches; the cases: {}",
            names.join(", ")
        )));
    }
    let gpu = Gpu::new(o.backend)?;
    let mut size = o.size;
    let mut results = Vec::new();
    let mut renderer = (o.mode == Mode::Offscreen).then(|| Renderer::new(&gpu, FORMAT));
    for case in chosen {
        let result = match &mut renderer {
            Some(r) => CaseResult::new(&case, offscreen(&gpu, r, case, (o.size, o.frames))?),
            None => {
                let (result, shown) = in_window(&o.exe, o.backend, case, o.seconds)?;
                size = shown;
                result
            }
        };
        each(&result);
        results.push(result);
    }
    let setup = Setup {
        mode: o.mode.to_string(),
        size,
        vsync: false,
        screen_shared: o.screen_shared.clone(),
        runner: "rust".to_string(),
        commit: o.commit.clone(),
    };
    Ok(BenchFile {
        schema: BENCH_SCHEMA,
        environment: Environment::of(&gpu, setup),
        results,
    })
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Mode::Offscreen => "offscreen",
            Mode::Window => "window",
        })
    }
}
