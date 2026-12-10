//! What a resource is, and how an id carries it.

use std::fmt;

/// A kind of graphics resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Window = 1,
    Mesh = 2,
    Camera = 3,
    Grid = 4,
    Sprites = 5,
    Texture = 6,
    Instances = 7,
    Tree = 8,
    Lights = 9,
    Sky = 10,
    Spray = 11,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::Window,
        Kind::Mesh,
        Kind::Camera,
        Kind::Grid,
        Kind::Sprites,
        Kind::Texture,
        Kind::Instances,
        Kind::Tree,
        Kind::Lights,
        Kind::Sky,
        Kind::Spray,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Window => "window",
            Kind::Mesh => "mesh",
            Kind::Camera => "camera",
            Kind::Grid => "grid",
            Kind::Sprites => "sprites",
            Kind::Texture => "texture",
            Kind::Instances => "set of instances",
            Kind::Tree => "tree",
            Kind::Lights => "set of lights",
            Kind::Sky => "sky",
            Kind::Spray => "spray",
        }
    }

    /// The kind an id names, if it is a graphics id at all.
    pub fn of(id: i64) -> Option<Kind> {
        let code = crate::id::unpack(id)?.0;
        Kind::ALL.into_iter().find(|k| *k as u8 == code)
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
