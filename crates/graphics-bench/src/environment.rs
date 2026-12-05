//! Where a run was made, recorded beside its numbers so results from
//! different machines, drivers and settings are never mixed up.

use serde::{Deserialize, Serialize};

use graphics_image::Size;
use graphics_wgpu::Gpu;

/// The machine, GPU, driver and settings of one bench run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Environment {
    pub host: String,
    pub os: String,
    pub arch: String,
    /// The adapter's name.
    pub gpu: String,
    /// The driver as it names itself (KosmicKrisp, MoltenVK, NVIDIA),
    /// empty when the backend does not say.
    pub driver: String,
    /// The driver's version or details, when given.
    pub driver_info: String,
    pub backend: String,
    /// "offscreen" (each frame waited for) or "window" (as shown).
    pub mode: String,
    pub width: u32,
    pub height: u32,
    pub vsync: bool,
    /// Samples a pixel (multisampling).
    pub samples: u32,
    /// "yes", "no" or "unknown": a shared screen (remote viewing)
    /// slows what a window shows, so compare only unshared runs.
    pub screen_shared: String,
    /// "rust" (xetal-gfx) or "x_etal" (bench/bench.xtl via xetal-xg).
    pub runner: String,
    /// The commit xetal-gfx was built from.
    pub commit: String,
}

/// What the caller knows of a run that the GPU does not say.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub mode: String,
    pub size: Size,
    pub vsync: bool,
    pub screen_shared: String,
    pub runner: String,
    pub commit: String,
}

impl Environment {
    /// The environment of a run on `gpu` set up as `setup` says.
    pub fn of(gpu: &Gpu, setup: Setup) -> Self {
        let info = gpu.adapter.get_info();
        Environment {
            host: hostname(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            gpu: info.name,
            driver: info.driver,
            driver_info: info.driver_info,
            backend: gpu.backend().to_string(),
            mode: setup.mode,
            width: setup.size.width,
            height: setup.size.height,
            vsync: setup.vsync,
            samples: graphics_targets::SAMPLES,
            screen_shared: setup.screen_shared,
            runner: setup.runner,
            commit: setup.commit,
        }
    }
}

/// This machine's name, short (to its first dot): Linux's kernel
/// hostname, else the `hostname` command's (macOS, Windows), else
/// "unknown".
pub fn hostname() -> String {
    let command = || {
        let out = std::process::Command::new("hostname").output().ok()?;
        String::from_utf8(out.stdout).ok()
    };
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .or_else(command)
        .and_then(|s| s.trim().split('.').next().map(str::to_string))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}
