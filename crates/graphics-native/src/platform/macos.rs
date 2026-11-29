//! Finding the Vulkan loader on macOS. wgpu opens it by its bare name,
//! `libvulkan.dylib`, which dyld looks for only in /usr/lib and the
//! directories of `DYLD_FALLBACK_LIBRARY_PATH`, read when a process
//! starts. Homebrew (/opt/homebrew/lib) and the LunarG SDK
//! ($VULKAN_SDK/lib) install it elsewhere, so before using Vulkan the
//! command line starts itself again, once, with the loader's directory
//! added to that variable: no one has to export it by hand.

use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

use graphics_core::Error;

const LOADER: &str = "libvulkan.dylib";
const FALLBACK: &str = "DYLD_FALLBACK_LIBRARY_PATH";

/// Where a Vulkan loader may be installed, most specific first.
pub fn candidates(vulkan_sdk: Option<&str>) -> Vec<PathBuf> {
    let sdk = vulkan_sdk.map(|s| Path::new(s).join("lib"));
    sdk.into_iter()
        .chain(["/opt/homebrew/lib", "/usr/local/lib"].map(PathBuf::from))
        .collect()
}

/// The directory to add to the fallback path: the first candidate
/// holding the loader, unless the path already lists one that does.
pub fn loader_dir(
    fallback: Option<&str>,
    candidates: &[PathBuf],
    has_loader: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let listed = fallback.unwrap_or("").split(':').filter(|d| !d.is_empty());
    if listed.map(Path::new).any(&has_loader) {
        return None;
    }
    candidates.iter().find(|d| has_loader(d)).cloned()
}

/// The fallback path with `dir` first, keeping what was there and
/// dyld's default (/usr/lib) when nothing was.
pub fn with_dir(fallback: Option<&str>, dir: &Path) -> String {
    let rest = fallback.filter(|f| !f.is_empty()).unwrap_or("/usr/lib");
    format!("{}:{rest}", dir.display())
}

/// Make the Vulkan loader findable: when it is installed where dyld
/// will not look, run this program again with the path set (this call
/// then never returns). Otherwise do nothing and let wgpu report.
pub fn find_vulkan_loader() -> Result<(), Error> {
    let fallback = std::env::var(FALLBACK).ok();
    let sdk = std::env::var("VULKAN_SDK").ok();
    let has_loader = |d: &Path| d.join(LOADER).is_file();
    let Some(dir) = loader_dir(fallback.as_deref(), &candidates(sdk.as_deref()), has_loader) else {
        return Ok(());
    };
    let exe = std::env::current_exe()
        .map_err(|e| Error::Gpu(format!("cannot find this program to restart it: {e}")))?;
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let e = std::process::Command::new(exe)
        .args(args)
        .env(FALLBACK, with_dir(fallback.as_deref(), &dir))
        .exec();
    Err(Error::Gpu(format!(
        "cannot restart with the Vulkan loader in {}: {e}",
        dir.display()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brew(d: &Path) -> bool {
        d == Path::new("/opt/homebrew/lib")
    }

    #[test]
    fn the_sdk_comes_first() {
        let c = candidates(Some("/Users/x/VulkanSDK/1.4/macOS"));
        assert_eq!(c[0], PathBuf::from("/Users/x/VulkanSDK/1.4/macOS/lib"));
        assert_eq!(candidates(None)[0], PathBuf::from("/opt/homebrew/lib"));
    }

    #[test]
    fn finds_the_first_candidate_with_the_loader() {
        let c = candidates(None);
        let dir = loader_dir(None, &c, brew);
        assert_eq!(dir, Some(PathBuf::from("/opt/homebrew/lib")));
        assert_eq!(loader_dir(None, &c, |_| false), None);
    }

    #[test]
    fn nothing_to_do_when_the_path_already_finds_it() {
        let c = candidates(None);
        assert_eq!(loader_dir(Some("/a:/opt/homebrew/lib"), &c, brew), None);
    }

    #[test]
    fn the_new_path_keeps_the_old() {
        let d = Path::new("/opt/homebrew/lib");
        assert_eq!(with_dir(None, d), "/opt/homebrew/lib:/usr/lib");
        assert_eq!(with_dir(Some(""), d), "/opt/homebrew/lib:/usr/lib");
        assert_eq!(with_dir(Some("/a"), d), "/opt/homebrew/lib:/a");
    }
}
