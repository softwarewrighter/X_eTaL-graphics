//! How textures are sampled, by name.

use std::str::FromStr;

/// How textures are sampled: nearest (square texels, the early games'
/// look) or linear (smooth, with mipmaps).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    #[default]
    Linear,
}

impl Filter {
    pub fn name(self) -> &'static str {
        match self {
            Filter::Nearest => "nearest",
            Filter::Linear => "linear",
        }
    }
}

impl FromStr for Filter {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [Filter::Nearest, Filter::Linear]
            .into_iter()
            .find(|f| f.name() == s)
            .ok_or_else(|| format!("unknown filter '{s}' (valid: nearest, linear)"))
    }
}
