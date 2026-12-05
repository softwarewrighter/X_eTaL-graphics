//! The `xetal-gfx` command line: its parts as a library so they are
//! tested without running the binary (CLI output itself is pinned by
//! reg-rs goldens under `reg/`).

pub mod bench;
pub mod cli;
pub mod info;
pub mod report;
pub mod version;
