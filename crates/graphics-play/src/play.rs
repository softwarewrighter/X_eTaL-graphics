//! A demo's scene and what its keys and mouse have done to it.

use graphics_math::{FirstPerson, Grid};
use graphics_scene::{FieldParams, RoomsParams, Scene, SceneParams};

use crate::Look;
use crate::keys::{field_key, rooms_key};

/// How far from a wall the walker's middle stays, in meters.
const BODY_RADIUS: f32 = 0.3;
/// How fast the cube turns.
const DEGREES_PER_SECOND: f32 = 45.0;

/// The scene shown, the walker, and what the keys have picked.
#[derive(Clone, Debug)]
pub struct Play {
    scene: Scene,
    look: Look,
    camera: FirstPerson,
    level: Option<Grid>,
    field: FieldParams,
    rooms: RoomsParams,
    frames: u64,
}

impl Play {
    pub fn new(scene: Scene) -> Self {
        Play {
            scene,
            look: Look::default(),
            camera: scene.start().unwrap_or_default(),
            level: scene.level().map(|level| level.grid),
            field: FieldParams::default(),
            rooms: RoomsParams::default(),
            frames: 0,
        }
    }

    /// Show `scene` from its start, the mouse let go (what the keys
    /// picked is kept).
    pub fn show(&mut self, scene: Scene) {
        let (field, rooms) = (self.field, self.rooms);
        *self = Play {
            field,
            rooms,
            ..Play::new(scene)
        };
    }

    pub fn scene(&self) -> Scene {
        self.scene
    }

    /// Whether the scene is walked through (the mouse may be grabbed).
    pub fn first_person(&self) -> bool {
        self.scene.start().is_some()
    }

    /// The walker's keys held and mouse movement.
    pub fn look(&mut self) -> &mut Look {
        &mut self.look
    }

    /// The key with `code` went down or up: None if this scene has no
    /// use for it, else what it changed, said when there is something
    /// to say.
    pub fn key(&mut self, code: &str, pressed: bool) -> Option<Option<String>> {
        if self.first_person() && self.look.key(code, pressed) {
            return Some(None);
        }
        if !pressed {
            return None;
        }
        let said = match self.scene {
            Scene::Instancing => field_key(&mut self.field, code),
            Scene::Rooms => rooms_key(&mut self.rooms, code),
            _ => None,
        };
        said.map(Some)
    }

    /// The next frame's parameters, `seconds` after the page started and
    /// `step` seconds after the last frame: the walker turned and moved,
    /// the walls stopping it.
    pub fn params(&mut self, seconds: f64, step: f32) -> SceneParams {
        let before = self.camera.position;
        self.look.apply(&mut self.camera, step);
        if let Some(level) = &self.level {
            let moved = self.camera.position - before;
            self.camera.position = level.slide(before, moved, BODY_RADIUS);
        }
        let tenth = self.field.tenth.map(|_| (self.frames % 10) as usize);
        self.frames += 1;
        SceneParams {
            angle_deg: seconds as f32 * DEGREES_PER_SECOND,
            camera: self.camera,
            field: FieldParams {
                time: seconds,
                tenth,
                ..self.field
            },
            rooms: RoomsParams {
                time: seconds,
                ..self.rooms
            },
            ..Default::default()
        }
    }
}
