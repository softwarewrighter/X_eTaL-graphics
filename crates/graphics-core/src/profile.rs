//! Capability profiles G0-G3 (plan P10) and their classification.

use std::fmt;

use serde::Serialize;

use crate::{Capabilities, Feature, KeyLimits};

/// A capability profile; higher includes more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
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

/// The highest profile `caps` satisfies, from features and limits only:
/// G1 is the WebGPU baseline (compute, compliant, WebGPU default
/// limits); G2 adds indirect-first-instance, timestamp queries and the
/// G2 limits (GPU culling, indirect drawing, GPU timing); G3 adds ray
/// queries or mesh shaders on top of G2.
pub fn classify(caps: &Capabilities) -> Profile {
    let g1 = caps.compute && caps.webgpu_compliant && caps.limits.meets(&KeyLimits::G1_MIN);
    let g2 = g1
        && caps.has(Feature::IndirectFirstInstance)
        && caps.has(Feature::TimestampQuery)
        && caps.limits.meets(&KeyLimits::G2_MIN);
    let g3 = g2 && (caps.has(Feature::RayQuery) || caps.has(Feature::MeshShader));
    match (g1, g2, g3) {
        (_, _, true) => Profile::G3,
        (_, true, _) => Profile::G2,
        (true, _, _) => Profile::G1,
        _ => Profile::G0,
    }
}
