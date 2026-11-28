//! The --version block: version, copyright, license, repository, then
//! build information (host, commit, timestamp from build.rs).

/// What `xetal-gfx --version` (and `-V`) prints after the name.
pub const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\nCopyright (c) 2026 Michael A Wright",
    "\nLicense: MIT",
    "\nRepository: https://github.com/softwarewrighter/X_eTaL-graphics",
    "\n",
    "\nBuild Information",
    "\n  Host: ",
    env!("BUILD_HOST"),
    "\n  Commit: ",
    env!("GIT_HASH"),
    "\n  Timestamp: ",
    env!("BUILD_TIMESTAMP"),
);
