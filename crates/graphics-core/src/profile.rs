//! Capability profiles G0-G3 (plan P10). Classification from an
//! adapter's features and limits arrives with `xetal-gfx info`.

use std::fmt;

/// A capability profile; higher includes more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Profile {
    G0,
    G1,
    G2,
    G3,
}

impl Profile {
    /// Every profile, lowest first.
    pub const ALL: [Profile; 4] = [Profile::G0, Profile::G1, Profile::G2, Profile::G3];

    /// What the profile is for, in a few words.
    pub fn meaning(self) -> &'static str {
        match self {
            Profile::G0 => "compatibility",
            Profile::G1 => "portable modern",
            Profile::G2 => "advanced desktop",
            Profile::G3 => "backend-specific experiments",
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
