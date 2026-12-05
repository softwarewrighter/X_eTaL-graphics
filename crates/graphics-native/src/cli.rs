//! Command-line arguments.

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use graphics_core::Backend;
use graphics_image::Size;
use graphics_wgpu::{Filter, Scene};

use crate::version::VERSION;

/// Portable GPU graphics for X_eTaL: Metal, Vulkan, DX12, WebGPU via wgpu.
#[derive(Debug, Parser)]
#[command(
    name = "xetal-gfx",
    version = VERSION,
    long_version = VERSION,
    long_about = "Portable GPU graphics for X_eTaL: one Rust renderer on wgpu with WGSL \
                  shaders, drawing on Metal, Vulkan, Direct3D 12, OpenGL or WebGPU. It \
                  lists the backends a platform offers, describes adapters and their \
                  capability profiles (G0-G3), renders scenes offscreen to PNG files, \
                  and shows them in a window with frame timing.",
    after_long_help = include_str!("cli_help.txt")
)]
pub struct Cli {
    /// Backend: auto (the platform's primary), metal, vulkan, dx12, gl,
    /// webgpu. An unavailable backend is an error, never a fallback.
    #[arg(long, global = true, env = "XETAL_GFX_BACKEND", default_value = "auto")]
    pub backend: Backend,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// List the backends this platform offers and the one selected
    Backends {
        /// List every platform's backends instead
        #[arg(long)]
        all: bool,
    },
    /// Describe the selected backend's adapters: driver, features,
    /// limits and capability profile (G0-G3)
    Info {
        /// Print JSON (schema 1) instead of text
        #[arg(long)]
        json: bool,
    },
    /// Render a scene offscreen (no window) to a PNG file
    Render {
        /// The scene: triangle, cube, walk, maze (the first-person scenes
        /// from their start), instancing (1000 cubes, still)
        scene: Scene,
        /// The cube's rotation in degrees
        #[arg(long, default_value_t = 30.0)]
        angle: f32,
        /// The PNG file to write (its directory is created)
        #[arg(long)]
        out: PathBuf,
        /// Image size, WxH
        #[arg(long, default_value = "512x512")]
        size: Size,
        /// Texture sampling: linear (smooth, mipmapped) or nearest
        /// (square texels, the early first-person games' look)
        #[arg(long, default_value = "linear")]
        filter: Filter,
    },
    /// Show a scene in a window with frame timing (Escape quits)
    Demo {
        /// The scene: triangle, cube (turning), walk or maze (WASD or
        /// arrows move, Space and Shift rise and sink, the mouse looks; click to
        /// grab the cursor, Escape releases it), instancing (cubes moving:
        /// 1 to 4 pick 100 to 100000, m sends every row or a tenth a frame)
        scene: Scene,
        /// Texture sampling: linear (smooth, mipmapped) or nearest
        /// (square texels, the early first-person games' look)
        #[arg(long, default_value = "linear")]
        filter: Filter,
        /// Wait for the display's refresh (on) or draw as fast as possible (off)
        #[arg(long, value_enum, default_value_t = Switch::On)]
        vsync: Switch,
        /// Quit by itself after this many seconds
        #[arg(long)]
        seconds: Option<f64>,
        /// Save the frame the window shows after one second of drawing
        /// as a PNG (what was presented, not a separate render)
        #[arg(long)]
        capture: Option<PathBuf>,
        /// Write the run's timing and counters as JSON (schema 1) on exit
        #[arg(long)]
        json_metrics: Option<PathBuf>,
    },
}

/// An on/off switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Switch {
    On,
    Off,
}
