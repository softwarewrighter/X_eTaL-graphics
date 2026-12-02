//! Which scene to draw, by name, and what changes it from frame to
//! frame.

use std::fmt;
use std::str::FromStr;

use graphics_math::FirstPerson;

/// A scene the renderer can draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Triangle,
    Cube,
    /// A level to walk through with a first-person camera.
    Walk,
}

/// What changes a scene from frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneParams {
    /// The cube's rotation in degrees.
    pub angle_deg: f32,
    /// The walk scene's camera.
    pub camera: FirstPerson,
    /// How textures are sampled.
    pub filter: Filter,
}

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

impl Scene {
    pub const ALL: [Scene; 3] = [Scene::Triangle, Scene::Cube, Scene::Walk];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Triangle => "triangle",
            Scene::Cube => "cube",
            Scene::Walk => "walk",
        }
    }
}

impl fmt::Display for Scene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Scene {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Scene::ALL
            .into_iter()
            .find(|sc| sc.name() == s)
            .ok_or_else(|| {
                let names: Vec<&str> = Scene::ALL.iter().map(|sc| sc.name()).collect();
                format!("unknown scene '{s}' (valid: {})", names.join(", "))
            })
    }
}
