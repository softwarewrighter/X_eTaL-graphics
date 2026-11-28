//! Text reports: which backends each platform offers.

use graphics_core::{Backend, Platform};

/// One line for `platform`: its backends, the primary marked, and the
/// one `requested` resolves to marked selected (none if unavailable).
pub fn backends_on(platform: Platform, requested: Backend) -> String {
    let selected = platform.resolve(requested).ok();
    line(platform, selected)
}

/// One line per platform, nothing selected.
pub fn backends_all() -> String {
    Platform::ALL.into_iter().map(|p| line(p, None)).collect()
}

fn line(platform: Platform, selected: Option<Backend>) -> String {
    let items: Vec<String> = platform
        .backends()
        .iter()
        .map(|&b| item(b, b == platform.primary(), Some(b) == selected))
        .collect();
    format!("{platform}: {}\n", items.join(", "))
}

fn item(backend: Backend, primary: bool, selected: bool) -> String {
    match (primary, selected) {
        (true, true) => format!("{backend} (primary, selected)"),
        (true, false) => format!("{backend} (primary)"),
        (false, true) => format!("{backend} (selected)"),
        (false, false) => backend.to_string(),
    }
}
