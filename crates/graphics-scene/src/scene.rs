//! Which scene to draw, by name, and what changes it from frame to
//! frame.

use std::fmt;
use std::str::FromStr;

use glam::Vec3;
use graphics_math::{FirstPerson, Level};
use graphics_rooms::RoomMap;

use crate::Filter;

/// The maze scene's map (an original level).
const MAZE: &str = include_str!("../../../levels/maze.map");
/// The rooms scene's map (levels/rooms.glb is made from it).
const ROOMS: &str = include_str!("../../../levels/rooms.map");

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
    /// Rooms from glTF under a sky, lit by many moving point lights,
    /// with fire and a fountain, walked through in first person.
    Rooms,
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
    /// The rooms scene's lights and time.
    pub rooms: RoomsParams,
}

/// The rooms scene's moving lights (the braziers' are always there),
/// the seconds since they started moving, whether the sun and the
/// braziers' lights cast shadows, and whether its frames are finished
/// (exposure, bloom, ambient occlusion, tonemapping).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomsParams {
    pub lights: usize,
    pub time: f64,
    pub shadows: bool,
    pub finished: bool,
}

impl RoomsParams {
    /// The moving lights the demos' keys 1 to 4 pick.
    pub const LIGHTS: [usize; 4] = [16, 64, 256, 1024];
}

impl Default for RoomsParams {
    fn default() -> Self {
        RoomsParams {
            lights: 64,
            time: 0.0,
            shadows: true,
            finished: true,
        }
    }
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

impl FieldParams {
    /// The cubes the demos' keys 1 to 4 pick.
    pub const COUNTS: [usize; 4] = [100, 1000, 10_000, 100_000];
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

impl Scene {
    pub const ALL: [Scene; 6] = [
        Scene::Triangle,
        Scene::Cube,
        Scene::Walk,
        Scene::Maze,
        Scene::Instancing,
        Scene::Rooms,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Triangle => "triangle",
            Scene::Cube => "cube",
            Scene::Walk => "walk",
            Scene::Maze => "maze",
            Scene::Instancing => "instancing",
            Scene::Rooms => "rooms",
        }
    }

    /// Where a first-person scene starts; None for the others.
    pub fn start(self) -> Option<FirstPerson> {
        match self {
            Scene::Walk => Some(FirstPerson::default()),
            Scene::Maze => Scene::Maze.level().map(|level| level.start),
            Scene::Rooms => RoomMap::parse(ROOMS).ok().map(|m| {
                let (at, yaw) = m.start;
                FirstPerson::new(Vec3::from_array(at), yaw, 0.0)
            }),
            Scene::Triangle | Scene::Cube | Scene::Instancing => None,
        }
    }

    /// The level a scene is built from (its walls stop the camera).
    pub fn level(self) -> Option<Level> {
        match self {
            Scene::Maze => Level::parse(MAZE).ok(),
            Scene::Rooms => Level::parse(&RoomMap::parse(ROOMS).ok()?.level_text()).ok(),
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
