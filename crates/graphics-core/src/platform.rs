//! The platforms we build for and the backends each offers (plan P3).

use std::fmt;

use crate::{Backend, Error};

/// A target platform. iOS and iPadOS are out of scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    MacOs,
    Linux,
    Windows,
    Android,
    Web,
}

impl Platform {
    /// Every platform, in the order docs list them.
    pub const ALL: [Platform; 5] = [
        Platform::MacOs,
        Platform::Linux,
        Platform::Windows,
        Platform::Android,
        Platform::Web,
    ];

    /// The platform this binary was built for.
    pub fn current() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::MacOs
        } else if cfg!(target_os = "android") {
            Platform::Android
        } else if cfg!(target_os = "windows") {
            Platform::Windows
        } else if cfg!(target_arch = "wasm32") {
            Platform::Web
        } else {
            Platform::Linux
        }
    }

    /// The backends offered here, the primary first. On macOS, Vulkan
    /// means a Vulkan driver over Metal (KosmicKrisp, plan P4).
    pub fn backends(self) -> &'static [Backend] {
        use Backend::*;
        match self {
            Platform::MacOs => &[Metal, Vulkan],
            Platform::Linux => &[Vulkan, Gl],
            Platform::Windows => &[Dx12, Vulkan, Gl],
            Platform::Android => &[Vulkan, Gl],
            Platform::Web => &[WebGpu],
        }
    }

    /// The backend `auto` means here.
    pub fn primary(self) -> Backend {
        self.backends()[0]
    }

    /// Whether `backend` is offered here (`Auto` is not a backend).
    pub fn offers(self, backend: Backend) -> bool {
        self.backends().contains(&backend)
    }

    /// The backend to use for a request: never a silent fallback (P5).
    pub fn resolve(self, requested: Backend) -> Result<Backend, Error> {
        match requested {
            Backend::Auto => Ok(self.primary()),
            b if self.offers(b) => Ok(b),
            b => Err(Error::Unavailable {
                backend: b,
                platform: self,
            }),
        }
    }

    /// The name docs and messages use.
    pub fn name(self) -> &'static str {
        match self {
            Platform::MacOs => "macos",
            Platform::Linux => "linux",
            Platform::Windows => "windows",
            Platform::Android => "android",
            Platform::Web => "web",
        }
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
