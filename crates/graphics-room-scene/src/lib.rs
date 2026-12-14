//! The rooms scene on the GPU (`xetal-gfx demo rooms`, the benchmark's
//! rooms cases): levels/rooms.glb drawn as a node tree, as the
//! operations draw a GLB, under a sky; lit by moving point lights
//! through clustered forward shading and by the braziers; fire rising
//! from the braziers and the fountain's water, as sprays.

mod rooms;

pub use rooms::{POST, RoomScene, SKY, SUN};
