//! CPU-side images for X_eTaL-graphics: sizes, RGBA8 buffers, GPU row
//! padding, comparison under a tolerance and PNG goldens (plan P7).
//! No GPU here: everything is tested on any host.

mod compare;
mod golden;
mod mips;
mod patterns;
mod png;
mod rgba;

pub use compare::{Comparison, Tolerance, compare, diff_image};
pub use golden::Golden;
pub use graphics_size::Size;
pub use mips::{mip_chain, mip_chain_linear};
pub use patterns::Pattern;
pub use png::{load_png, save_png};
pub use rgba::{Rgba8, bgra_to_rgba, padded_row_bytes, unpad_rows};
