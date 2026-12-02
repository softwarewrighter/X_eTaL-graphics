//! Which scene to draw, by name, and what changes it from frame to
//! frame.

use std::fmt;
use std::str::FromStr;

/// A scene the renderer can draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Triangle,
    Cube,
}

/// What changes a scene from frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneParams {
    /// The cube's rotation in degrees.
    pub angle_deg: f32,
}

impl Scene {
    pub const ALL: [Scene; 2] = [Scene::Triangle, Scene::Cube];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Triangle => "triangle",
            Scene::Cube => "cube",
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
