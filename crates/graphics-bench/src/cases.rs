//! What is measured: the scenes at their starts, the instancing field
//! at each count (every row sent a frame or a tenth of them), and the
//! rooms with more and more moving lights, shadowed and finished, once
//! without shadows and once unfinished, for what they cost.

use std::fmt;
use std::str::FromStr;

use graphics_wgpu::{FieldParams, Filter, RoomsParams, Scene, SceneParams};

/// The instancing field's counts, as the demo's keys 1 to 4 pick them.
pub const COUNTS: [usize; 4] = [100, 1000, 10_000, 100_000];

/// The rooms' moving lights, a case each.
pub const ROOM_LIGHTS: [usize; 3] = [16, 256, 1024];

/// Which rows of the field are sent a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rows {
    Every,
    Tenth,
}

/// The rooms' moving lights for the cases without shadows and
/// unfinished.
pub const UNSHADOWED: usize = 256;

/// One measured case: a scene, and for the instancing field its count
/// and rows, for the rooms their moving lights, whether shadows are
/// cast and whether its frames are finished (exposure, bloom, ambient
/// occlusion, tonemapping; count 0 for the other scenes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    pub scene: Scene,
    pub count: usize,
    pub rows: Rows,
    pub shadows: bool,
    pub finished: bool,
}

/// Every case, in the order they run: triangle, cube, maze, the field
/// from 100 to 100,000 cubes (every row then a tenth), then the rooms
/// from 16 to 1,024 moving lights, then 256 without shadows and 256
/// unfinished.
pub fn cases() -> Vec<Case> {
    let still = |scene| Case {
        scene,
        count: 0,
        rows: Rows::Every,
        shadows: true,
        finished: true,
    };
    let field = COUNTS.into_iter().flat_map(|count| {
        [Rows::Every, Rows::Tenth].map(|rows| Case {
            scene: Scene::Instancing,
            count,
            rows,
            shadows: true,
            finished: true,
        })
    });
    let room = |count, (shadows, finished)| Case {
        scene: Scene::Rooms,
        count,
        rows: Rows::Every,
        shadows,
        finished,
    };
    let rooms = ROOM_LIGHTS
        .into_iter()
        .map(move |count| room(count, (true, true)))
        .chain([
            room(UNSHADOWED, (false, true)),
            room(UNSHADOWED, (true, false)),
        ]);
    [Scene::Triangle, Scene::Cube, Scene::Maze]
        .map(still)
        .into_iter()
        .chain(field)
        .chain(rooms)
        .collect()
}

impl Case {
    /// Its name in results: the scene's, instancing-COUNT-ROWS,
    /// rooms-LIGHTS, rooms-LIGHTS-unshadowed or rooms-LIGHTS-unfinished.
    pub fn name(&self) -> String {
        match self.scene {
            Scene::Instancing => format!("instancing-{}-{}", self.count, self.rows),
            Scene::Rooms if !self.shadows => format!("rooms-{}-unshadowed", self.count),
            Scene::Rooms if !self.finished => format!("rooms-{}-unfinished", self.count),
            Scene::Rooms => format!("rooms-{}", self.count),
            scene => scene.to_string(),
        }
    }

    /// What frame `frame` draws, at 60 frames a second: the cube
    /// turning, the field moving (its tenth changing each frame), the
    /// rooms' lights and sprays moving.
    pub fn params(&self, frame: u64) -> SceneParams {
        let seconds = frame as f64 / 60.0;
        let tenth = (self.rows == Rows::Tenth).then_some((frame % 10) as usize);
        SceneParams {
            angle_deg: (30.0 + 45.0 * seconds) as f32,
            filter: Filter::Linear,
            camera: self.scene.start().unwrap_or_default(),
            field: FieldParams {
                count: self.count.max(1),
                time: seconds,
                tenth,
            },
            rooms: RoomsParams {
                lights: self.count,
                time: seconds,
                shadows: self.shadows,
                finished: self.finished,
            },
        }
    }
}

impl fmt::Display for Rows {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Rows::Every => "every",
            Rows::Tenth => "tenth",
        })
    }
}

impl FromStr for Rows {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "every" => Ok(Rows::Every),
            "tenth" => Ok(Rows::Tenth),
            _ => Err(format!("rows '{s}': every or tenth")),
        }
    }
}
