//! Extensions in `xetal-xg`: which packages to load, as in xetal-x
//! (crates/xetal-x/src/ext.rs at EXTENSIONS_COMMIT), but with graphics
//! always loaded and linked in, and no window-owning package of
//! xetal-x's (canvas, scene) linked: those run under xetal-x.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use xetal_base::Diagnostic;
use xetal_ext_loader::{Package, Registry};

/// The graphics package's directory (this repository's extension/).
const GRAPHICS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extension");

/// Where X_eTaL-extensions' own packages (clock, hello, ...) are built
/// in the pinned clone (`cargo build --release -p xetal-ext-clock` in
/// work/extensions).
const PINNED_BUILD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../work/extensions/target/release"
);

/// X_eTaL-extensions' shared libraries (the binding macro, Ffi.xtlm).
const SHARED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../work/extensions/lib");

/// Splits xetal-xg's own options -- `--ext DIR` (repeatable) and
/// `--ext-list` -- from the arguments handed to the vendored CLI. They
/// are read only before the first argument that is not an option, so a
/// program's own arguments are never taken.
pub fn split_args(
    args: impl IntoIterator<Item = OsString>,
) -> Result<(Vec<OsString>, Vec<PathBuf>, bool), String> {
    let mut args = args.into_iter();
    let mut rest: Vec<OsString> = args.next().into_iter().collect();
    let mut dirs = vec![PathBuf::from(GRAPHICS)];
    let mut list = false;
    while let Some(arg) = args.next() {
        if arg == "--ext" {
            let dir = args.next().ok_or("--ext needs a directory")?;
            dirs.push(PathBuf::from(dir));
        } else if let Some(dir) = arg.to_str().and_then(|a| a.strip_prefix("--ext=")) {
            dirs.push(PathBuf::from(dir));
        } else if arg == "--ext-list" {
            list = true;
        } else {
            rest.push(arg);
            rest.extend(args);
            break;
        }
    }
    if let Some(path) = std::env::var_os("XETAL_EXT_PATH") {
        dirs.extend(std::env::split_paths(&path).filter(|p| !p.as_os_str().is_empty()));
    }
    Ok((rest, dirs, list))
}

/// The packages in `dirs` (each a package or a directory of packages),
/// loaded into a registry, and the directories of their facades. A
/// package already loaded (graphics, named again) is loaded once.
pub fn load(dirs: &[PathBuf]) -> Result<(Registry, Vec<PathBuf>), Diagnostic> {
    let mut registry = Registry::new();
    let mut facades: Vec<PathBuf> = Vec::new();
    let build = build_dirs();
    let fail = |e: &dyn std::fmt::Display| Diagnostic::new("ext", e.to_string());
    for dir in dirs {
        for package in packages(dir)? {
            let m = package.manifest();
            if registry.extensions().contains(&m.name.as_str()) {
                continue;
            }
            if m.name == "graphics" {
                registry.load_static(xetal_ext_graphics::__xetal_extension::descriptor)
            } else if m.host {
                let why =
                    "must be linked into the host, and xetal-xg links only graphics (try xetal-x)";
                return Err(Diagnostic::new("ext", format!("{} {why}", m.name)));
            } else {
                registry.load_package(&package, &build)
            }
            .map_err(|e| fail(&e))?;
            if let Some(d) = package.facade().parent()
                && !facades.iter().any(|f| f == d)
            {
                facades.push(d.to_path_buf());
            }
        }
    }
    Ok((registry, facades))
}

/// `XETAL_PATH` with the facades' directories after the user's own, so
/// `"gx:" u_se< "Graphics"` finds Graphics.xtl, then X_eTaL-extensions'
/// shared libraries.
pub fn library_path(facades: &[PathBuf]) -> Option<OsString> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("XETAL_PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(facades.iter().cloned());
    let shared = PathBuf::from(SHARED);
    if shared.is_dir() {
        dirs.push(shared);
    }
    std::env::join_paths(dirs).ok()
}

fn packages(dir: &Path) -> Result<Vec<Package>, Diagnostic> {
    let open = |d: &Path| Package::open(d).map_err(|e| Diagnostic::new("ext", e.to_string()));
    if dir.join("extension.toml").is_file() {
        return Ok(vec![open(dir)?]);
    }
    let entries = std::fs::read_dir(dir)
        .map_err(|e| Diagnostic::new("ext", format!("{}: {e}", dir.display())))?;
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("extension.toml").is_file())
        .collect();
    dirs.sort();
    dirs.iter().map(|d| open(d)).collect()
}

/// Where Cargo puts extension libraries built beside this executable,
/// then where the pinned X_eTaL-extensions builds its own.
fn build_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_owned))
    {
        dirs.extend([dir.join("deps"), dir]);
    }
    dirs.push(PathBuf::from(PINNED_BUILD));
    dirs
}

/// `xetal-xg --ext-list`: every loaded function with its type.
pub fn listing(registry: &Registry) -> String {
    let mut out = String::new();
    for ext in registry.extensions() {
        out.push_str(&format!("{ext} {}\n", registry.version(ext).unwrap_or("")));
        for f in registry.functions(ext) {
            out.push_str(&format!(
                "  {}/{} : {}    # {}\n",
                ext, f.name, f.signature, f.doc
            ));
        }
    }
    out
}
