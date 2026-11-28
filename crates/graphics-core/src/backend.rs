//! Backend names as users write them (`--backend`, `XETAL_GFX_BACKEND`).

use std::fmt;
use std::str::FromStr;

use crate::Error;

/// A graphics backend, or `Auto` for the platform's primary one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Backend {
    Auto,
    Metal,
    Vulkan,
    Dx12,
    Gl,
    WebGpu,
}

impl Backend {
    /// Every backend, in the order help and errors list them.
    pub const ALL: [Backend; 6] = [
        Backend::Auto,
        Backend::Metal,
        Backend::Vulkan,
        Backend::Dx12,
        Backend::Gl,
        Backend::WebGpu,
    ];

    /// The name users type.
    pub fn name(self) -> &'static str {
        match self {
            Backend::Auto => "auto",
            Backend::Metal => "metal",
            Backend::Vulkan => "vulkan",
            Backend::Dx12 => "dx12",
            Backend::Gl => "gl",
            Backend::WebGpu => "webgpu",
        }
    }
}

impl fmt::Display for Backend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Backend {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let wanted = s.to_ascii_lowercase();
        Backend::ALL
            .into_iter()
            .find(|b| b.name() == wanted)
            .ok_or_else(|| Error::UnknownBackend(s.to_string()))
    }
}
