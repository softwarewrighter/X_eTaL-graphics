//! The rooms scene's makings, no GPU: levels/rooms.map read (rooms of
//! stone and brick, pillars, braziers, a courtyard open to the sky with
//! a pool and a fountain), its meshes a part a material, written as the
//! GLB the scene loads (levels/rooms.glb, made by `just rooms-glb`),
//! the map as a level to walk, and the lights and sprays the scene
//! moves (the same in Rust and in demos/05-rooms.xtl).

mod glb;
mod map;
mod motion;
mod parts;

pub use glb::rooms_glb;
pub use map::{CELL, RoomMap, WALL_HEIGHT};
pub use motion::{lights, sprays};
pub use parts::{Material, Part, parts};
