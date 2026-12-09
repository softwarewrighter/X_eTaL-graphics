//! The Vulkan loader's search on macOS.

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
