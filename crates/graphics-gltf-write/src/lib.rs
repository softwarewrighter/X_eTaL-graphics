//! The GLB fixtures the tests load, every byte from this code, so they
//! are free to use and easy to change: tests/fixtures/textured (every
//! texture map), and tests/fixtures/skinned (a tube bent by three
//! joints, and try-3D-modelling-engines' goblin made a skinned mesh, each part
//! weighted wholly to its own node, so a pose draws it as the rigid
//! goblin is drawn). The tests compare the files with what this writes
//! (`XETAL_GFX_FIXTURES=1` rewrites them).

mod art;
mod glb;
mod goblin;
mod shapes;
mod textured;
mod tube;

pub use glb::{Glb, edited};
pub use goblin::goblin;
pub use textured::textured;
pub use tube::tube;
