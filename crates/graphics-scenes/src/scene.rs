//! Which scene to draw, by name, and what changes it from frame to
//! frame.

use std::fmt;
use std::str::FromStr;

use graphics_math::{FirstPerson, Level};

/// The maze scene's map (an original level).
const MAZE: &str = include_str!("../../../levels/maze.map");

/// A scene the renderer can draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Triangle,
    Cube,
    /// A level to walk through with a first-person camera.
    Walk,
    /// A grid level (levels/maze.map) walked through in first person.
    Maze,
    /// A field of cubes, bobbing and turning, drawn instanced.
    Instancing,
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
    /// The instancing scene's field.
    pub field: FieldParams,
}

/// The instancing scene's field (graphics-arrays' `field`): how many
/// cubes, at what time, and which rows a frame sends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldParams {
    pub count: usize,
    /// Seconds since the field started moving.
    pub time: f64,
    /// Send only this tenth of the rows (0 to 9); None: every row.
    pub tenth: Option<usize>,
}

impl Default for FieldParams {
    fn default() -> Self {
        FieldParams {
            count: 1000,
            time: 0.0,
            tenth: None,
        }
    }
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
    pub const ALL: [Scene; 5] = [
        Scene::Triangle,
        Scene::Cube,
        Scene::Walk,
        Scene::Maze,
        Scene::Instancing,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Triangle => "triangle",
            Scene::Cube => "cube",
            Scene::Walk => "walk",
            Scene::Maze => "maze",
            Scene::Instancing => "instancing",
        }
    }

    /// Where a first-person scene starts; None for the others.
    pub fn start(self) -> Option<FirstPerson> {
        match self {
            Scene::Walk => Some(FirstPerson::default()),
            Scene::Maze => Scene::Maze.level().map(|level| level.start),
            Scene::Triangle | Scene::Cube | Scene::Instancing => None,
        }
    }

    /// The level a scene is built from (its walls stop the camera).
    pub fn level(self) -> Option<Level> {
        match self {
            Scene::Maze => Level::parse(MAZE).ok(),
            _ => None,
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
